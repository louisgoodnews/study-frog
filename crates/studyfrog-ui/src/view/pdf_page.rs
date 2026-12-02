//! One page of a PDF: its picture as a texture, the words found by the search, and the words the
//! user selects by dragging a rectangle.

use std::sync::Arc;

use eframe::egui::{self, Color32, ScrollArea, Sense, Vec2};
use studyfrog_pdf::render::Pixels;

use self::input::{place, select, snapshot};
use crate::msg::Msg;
use crate::pdf_types::{PageKey, PdfMsg, PdfView, Zoom};
use crate::pdf_ui::ink_types::InkMode;
use crate::view::pdf::ink;
use crate::view::pdf_paint;
pub use crate::view::pdf_texture::{mark_used, prune, texture};
use crate::view::pdf_touch;

mod input;

/// Logical pixels per point at 100 %.
pub(crate) const POINT_PX: f32 = 96.0 / 72.0;
const MARGIN: f32 = 24.0;

/// The picture for `key`, else any other picture of the same page.
pub fn picture_for(view: &PdfView, key: PageKey) -> Option<Arc<Pixels>> {
    let exact = view.pictures.iter().find(|(k, _)| *k == key);
    let same_page = view.pictures.iter().rev().find(|(k, _)| k.page == key.page);
    exact.or(same_page).map(|(_, px)| px.clone())
}

/// The largest scale (thousandths, a multiple of 50) at which a page of `page` points fits into a
/// texture of `max_side` texels a side and into the renderer's pixel budget. Above it the page
/// is drawn at this scale and stretched, rather than failing to render or to upload.
pub fn max_milli(page: (f32, f32), max_side: usize) -> f32 {
    let (w, h) = (page.0.max(1.0), page.1.max(1.0));
    let by_side = (max_side.saturating_sub(1) as f32) / w.max(h);
    let by_pixels = (studyfrog_pdf::limits::MAX_RENDER_PIXELS as f32 / (w * h)).sqrt();
    ((by_side.min(by_pixels) * 1000.0 / 50.0).floor() * 50.0).max(50.0)
}

/// The scale (thousandths of a pixel per point) and the size on screen in logical pixels.
pub(crate) fn layout(
    view: &PdfView,
    avail: Vec2,
    ppp: f32,
    page: (f32, f32),
    max_side: usize,
) -> (u32, f32) {
    layout_at(view.zoom, avail, ppp, page, max_side)
}

/// As `layout`, for the zoom `zoom`: a touch gesture lays the page out at its new zoom in the
/// frame it happens, so the picture and the scroll offset agree.
pub(crate) fn layout_at(
    zoom: Zoom,
    avail: Vec2,
    ppp: f32,
    page: (f32, f32),
    max_side: usize,
) -> (u32, f32) {
    let wide = (avail.x - MARGIN).max(100.0) / page.0.max(1.0);
    let high = (avail.y - MARGIN).max(100.0) / page.1.max(1.0);
    let logical = match zoom {
        Zoom::FitWidth => wide,
        Zoom::FitPage => wide.min(high),
        Zoom::Percent(p) => p as f32 / 100.0 * POINT_PX,
    };
    // Steps of 0.01 pixels per point: a coarser step (0.05) leaves the picture up to 9 % off the
    // screen at small scales, such as a FitPage page in a short window.
    let milli = ((logical * ppp * 100.0).round() * 10.0).clamp(50.0, 16000.0);
    (milli.min(max_milli(page, max_side)) as u32, logical)
}

/// Draw the shown page, scrollable, and ask for its picture when it is missing.
pub fn draw(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(size) = view
        .info
        .as_ref()
        .and_then(|i| i.pages.get(view.page))
        .copied()
    else {
        return;
    };
    prune(ui.ctx(), view);
    let (avail, ppp) = (ui.available_size(), ui.ctx().pixels_per_point());
    let (page, max_side) = ((size.width, size.height), ui.input(|i| i.max_texture_side));
    let origin = ui.available_rect_before_wrap().min;
    let gesture = ui.input(|i| pdf_touch::read(i, origin));
    let (_, now) = layout(view, avail, ppp, page, max_side);
    let prev = pdf_touch::scroll_offset(ui);
    // In write mode a touch writes (STORY-0266): it neither pans nor zooms, so the page keeps its place.
    let pinned = view.ink_mode == InkMode::Write && gesture.is_some();
    let touch = if pinned {
        Some(pdf_touch::TouchFrame {
            zoom: view.zoom,
            offset: prev,
        })
    } else {
        pdf_touch::touch_frame(view, gesture, prev, now, |z| {
            layout_at(z, avail, ppp, page, max_side).1
        })
    };
    let zoom = touch.map_or(view.zoom, |t| t.zoom);
    if zoom != view.zoom {
        out.push(Msg::Pdf(PdfMsg::SetZoom(zoom)));
    }
    let (milli, logical) = layout_at(zoom, avail, ppp, page, max_side);
    let key = PageKey {
        page: view.page,
        scale_milli: milli,
    };
    let mut area = ScrollArea::both().id_salt("pdf-page-scroll");
    if let Some(t) = touch {
        area = area.scroll_offset(t.offset);
    }
    let shown = area.show(ui, |ui| {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(size.width, size.height) * logical,
            Sense::click_and_drag(),
        );
        let touching = pdf_touch::touch_latched(ui, &response, gesture.is_some());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Image, true, format!("Page {}", view.page + 1))
        });
        match picture_for(view, key) {
            Some(px) => {
                let tex = texture(ui.ctx(), &view.path, key, &px);
                egui::Image::new(&tex).paint_at(ui, rect);
                mark_used(view, key, out);
            }
            None => {
                ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                if view.requested.contains(&key) {
                    ui.ctx().request_repaint();
                }
            }
        }
        if !view.pictures.iter().any(|(k, _)| *k == key) {
            out.push(Msg::Pdf(PdfMsg::Need(key)));
        }
        pdf_paint::paint_marks(view, ui, rect, logical);
        pdf_paint::paint_words(view, ui, rect, logical);
        pdf_paint::paint_links(view, ui, rect, logical);
        pdf_paint::paint_ink(view, ui, rect, logical);
        if view.ink_mode != InkMode::Off {
            ink::input(view, &response, rect, logical, out);
        } else if !pdf_paint::click_link(view, &response, rect, logical, out)
            // A finger drag pans the page, so it never selects words or draws a snapshot.
            && !touching
            && !place(view, &response, rect, logical, out)
            && !snapshot(view, ui, &response, rect, logical, out)
        {
            select(view, &response, rect, logical, out);
        }
        page_text(view, ui);
    });
    // A pinned page keeps the offset it was given, so a drag that scrolls anyway does not carry over.
    let kept = if pinned {
        prev
    } else {
        shown.state.unclamped_offset()
    };
    ui.ctx()
        .data_mut(|d| d.insert_temp(pdf_touch::offset_key(ui), kept));
}

/// The page's text as plain, selectable text, for screen readers and for copying.
fn page_text(view: &PdfView, ui: &mut egui::Ui) {
    egui::CollapsingHeader::new("Text of this page")
        .id_salt("pdf-page-text")
        .show(ui, |ui| match view.text.as_ref() {
            Some(t) if t.image_only => {
                ui.weak("This page is a picture and has no text.");
            }
            Some(t) if t.text.trim().is_empty() => {
                ui.weak("This page has no text.");
            }
            Some(t) => {
                ui.add(egui::Label::new(t.text.trim()).selectable(true));
            }
            None => {
                ui.weak("Reading the page ...");
            }
        });
}
