//! Draw the shown page: its picture, or a white place while it loads, with the marks, words, links
//! and ink over it, and the input that selects, places or follows them.
use eframe::egui::{self, Color32, ScrollArea, Sense, Vec2};

use super::input::{place, select, snapshot};
use super::scale::{layout, layout_at};
use super::{mark_used, picture_for, prune, texture};
use crate::msg::Msg;
use crate::pdf_types::{PageKey, PdfMsg, PdfView};
use crate::pdf_ui::ink_types::InkMode;
use crate::view::pdf::ink;
use crate::view::{pdf_paint, pdf_touch};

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
