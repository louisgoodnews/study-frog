//! The embedded PDF pane of the split view: the error state, the header, and the shown page with
//! its picture, marks, words, links and the highlight of the crop anchor.
use eframe::egui;

use super::header::draw_split_header;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::pdf_types::{PageKey, PdfMsg, PdfView};
use crate::state::State;
use crate::view::{pdf_page, pdf_paint};

/// Draw the embedded pane: the load error with a close button, else the header and the page.
pub(super) fn draw_embedded_pdf_pane(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let Some(view) = &state.pdf else {
        ui.weak(label(lang, "ui-pdf-split-opening"));
        return;
    };
    if let Some(err) = &view.error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            label_args(lang, "ui-pdf-split-load-error", &[("error", err)]),
        );
        if ui
            .button(label(lang, "ui-pdf-split-close"))
            .on_hover_text(label(lang, "ui-pdf-split-close-btn-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::CloseSplit));
        }
        return;
    }
    draw_split_header(state, view, ui, out);
    ui.separator();
    draw_embedded_page(state, view, ui, out);
}

/// Draw the shown page in a scroll area, asking for its picture when it is missing.
fn draw_embedded_page(state: &State, view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(size) = view
        .info
        .as_ref()
        .and_then(|i| i.pages.get(view.page))
        .copied()
    else {
        ui.weak(label(&state.lang, "ui-pdf-split-loading-page"));
        return;
    };
    pdf_page::prune(ui.ctx(), view);
    let (milli, logical) = pdf_page::layout(
        view,
        ui.available_size(),
        ui.ctx().pixels_per_point(),
        (size.width, size.height),
        ui.input(|i| i.max_texture_side),
    );
    let key = PageKey {
        page: view.page,
        scale_milli: milli,
    };
    egui::ScrollArea::both()
        .id_salt("pdf-split-page-scroll")
        .show(ui, |ui| {
            let (rect, response) = ui.allocate_exact_size(
                egui::Vec2::new(size.width, size.height) * logical,
                egui::Sense::click_and_drag(),
            );
            match pdf_page::picture_for(view, key) {
                Some(px) => {
                    let tex = pdf_page::texture(ui.ctx(), &view.path, key, &px);
                    egui::Image::new(&tex).paint_at(ui, rect);
                    pdf_page::mark_used(view, key, out);
                }
                None => {
                    ui.painter()
                        .rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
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
            if let Some(anchor) = &state.split_pdf.anchor
                && (anchor.page.saturating_sub(1)) as usize == view.page
            {
                pdf_paint::paint_crop_highlight(
                    ui,
                    anchor,
                    (size.width, size.height),
                    rect,
                    logical,
                    (state.split_pdf.flash_start_now, state.now),
                );
            }
            let _ = response;
        });
}
