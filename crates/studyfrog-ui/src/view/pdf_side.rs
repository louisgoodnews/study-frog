//! The side panel of the PDF screen: the outline, or a thumbnail of every page.

use eframe::egui::{self, ScrollArea, Sense, Vec2};

use studyfrog_store::overview::StackRow;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::pdf_types::{PageKey, PdfMsg, PdfView, Side, THUMB_SCALE_MILLI};
use crate::view::pdf_page::{mark_used, picture_for, texture};
use crate::view::{home_hero, pdf_extract, pdf_notes};

/// The width of a page thumbnail in the pages panel, in points.
const THUMB_WIDTH: f32 = 120.0;

/// Draws the document outline, indenting each entry by its level, and goes to the page of the entry that is clicked.
fn outline(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(info) = &view.info else { return };
    if info.outline.is_empty() {
        ui.weak(label(lang, "ui-pdf-side-no-outline"));
        return;
    }
    for entry in &info.outline {
        ui.horizontal(|ui| {
            ui.add_space(entry.level as f32 * 12.0);
            let here = entry.page == Some(view.page);
            let button = egui::Button::selectable(here, &entry.title);
            if ui
                .add(button)
                .on_hover_text(label(lang, "ui-pdf-side-outline-hint"))
                .clicked()
                && let Some(page) = entry.page
            {
                out.push(Msg::Pdf(PdfMsg::GoTo(page)));
            }
        });
    }
}

/// Draws the thumbnail of one page, requesting its picture when it is missing, and outlines the current page.
fn thumbnail(view: &PdfView, page: usize, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let size = view
        .info
        .as_ref()
        .and_then(|i| i.pages.get(page))
        .map_or((612.0, 792.0), |s| (s.width, s.height));
    let height = THUMB_WIDTH * size.1 / size.0.max(1.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(THUMB_WIDTH, height), Sense::click());
    let key = PageKey {
        page,
        scale_milli: THUMB_SCALE_MILLI,
    };
    if ui.is_rect_visible(rect) {
        match picture_for(view, key) {
            Some(px) => {
                let tex = texture(ui.ctx(), &view.path, key, &px);
                egui::Image::new(&tex).paint_at(ui, rect);
                mark_used(view, key, out);
            }
            None => {
                ui.painter()
                    .rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
                out.push(Msg::Pdf(PdfMsg::Need(key)));
            }
        }
    }
    if page == view.page {
        ui.painter().rect_stroke(
            rect,
            2.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    let page_num = (page + 1).to_string();
    ui.label(&page_num);
    if response
        .on_hover_text(label_args(
            lang,
            "ui-pdf-preview-page-num",
            &[("page", &page_num)],
        ))
        .clicked()
    {
        out.push(Msg::Pdf(PdfMsg::GoTo(page)));
    }
}

/// Draw the panel that `view.side` names, inside a redesign card (EPIC-073, STORY-0235).
pub fn draw(
    view: &PdfView,
    stacks: &[StackRow],
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ScrollArea::vertical()
        .id_salt("pdf-side-scroll")
        .show(ui, |ui| {
            home_hero::card(ui, |ui| match view.side {
                Side::Outline => outline(view, lang, ui, out),
                Side::Pages => {
                    let pages = view.info.as_ref().map_or(0, |i| i.page_count);
                    for page in 0..pages {
                        thumbnail(view, page, lang, ui, out);
                    }
                }
                Side::Notes => pdf_notes::list(view, lang, ui, out),
                Side::Extract => pdf_extract::draw(view, stacks, lang, ui, out),
                Side::Closed => {}
            });
        });
}
