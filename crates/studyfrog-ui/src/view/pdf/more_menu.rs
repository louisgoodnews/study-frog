//! The viewer's "More…" menu: back to the library, zoom, search hits, copy, arrange pages and the side
//! panels. The header keeps only Previous, Next and this button; everything here is one click further.
use super::toolbar_nav::{fit_presets, zoom_name};
use super::*;
use crate::model::ui_language::{LangState, label, label_args};
use crate::pdf_arrange_types::ArrangeMsg;
use crate::pdf_select::selected_text;

/// Draws the More menu of the PDF view with the back, zoom, search hit, copy, arrange and panel items.
pub(super) fn more(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.menu_button(label(lang, "ui-pdf-more"), |ui| {
        pdf_touch::scope(ui, |ui| {
            back_button(lang, ui, out);
            ui.separator();
            zoom_items(view, lang, ui, out);
            ui.separator();
            hit_items(view, lang, ui, out);
            ui.separator();
            copy_button(view, lang, ui);
            arrange_button(lang, ui, out);
            ui.separator();
            ui.menu_button(label(lang, "ui-pdf-panels"), |ui| {
                pdf_touch::scope(ui, |ui| side_buttons(view, lang, ui, out))
            })
            .response
            .on_hover_text(label(lang, "ui-pdf-panels-hint"));
        })
    })
    .response
    .on_hover_text(label(lang, "ui-pdf-more-hint"));
}

/// Draws the Back to library button, which closes the PDF.
fn back_button(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if ui
        .button(label(lang, "ui-pdf-back-library"))
        .on_hover_text(label(lang, "ui-pdf-back-library-hint"))
        .clicked()
    {
        msg(out, PdfMsg::Close);
        ui.close();
    }
}

/// Draws the current zoom, the zoom in and out buttons, and the fit presets.
fn zoom_items(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let zoom = zoom_name(view.zoom, lang);
    ui.weak(label_args(lang, "ui-pdf-zoom-label", &[("zoom", &zoom)]));
    if ui
        .button(label(lang, "ui-pdf-zoom-in"))
        .on_hover_text(label(lang, "ui-pdf-zoom-in-hint"))
        .clicked()
    {
        msg(out, PdfMsg::ZoomIn);
    }
    if ui
        .button(label(lang, "ui-pdf-zoom-out"))
        .on_hover_text(label(lang, "ui-pdf-zoom-out-hint"))
        .clicked()
    {
        msg(out, PdfMsg::ZoomOut);
    }
    fit_presets(view, lang, ui, out);
}

/// Draws the previous and next search hit buttons, enabled only while a search is active.
fn hit_items(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let searching = !view.query.trim().is_empty();
    if ui
        .add_enabled(searching, egui::Button::new(label(lang, "ui-pdf-prev-hit")))
        .on_hover_text(label(lang, "ui-pdf-prev-hit-hint"))
        .clicked()
    {
        msg(out, PdfMsg::PreviousHit);
    }
    if ui
        .add_enabled(searching, egui::Button::new(label(lang, "ui-pdf-next-hit")))
        .on_hover_text(label(lang, "ui-pdf-next-hit-hint"))
        .clicked()
    {
        msg(out, PdfMsg::NextHit);
    }
}

/// Draws the Arrange pages button, which starts the page arranger.
fn arrange_button(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if ui
        .button(label(lang, "ui-pdf-arrange-open"))
        .on_hover_text(label(lang, "ui-pdf-arrange-open-hint"))
        .clicked()
    {
        msg(out, PdfMsg::Arrange(ArrangeMsg::Start));
        ui.close();
    }
}

/// Draws the buttons that show the outline, pages, notes or extract panel, or hide the side panel.
fn side_buttons(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    for (side, key) in [
        (Side::Outline, "ui-pdf-side-outline"),
        (Side::Pages, "ui-pdf-side-pages"),
        (Side::Notes, "ui-pdf-side-notes"),
        (Side::Extract, "ui-pdf-side-extract"),
        (Side::Closed, "ui-pdf-side-hide"),
    ] {
        if ui
            .add(egui::Button::selectable(
                view.side == side,
                label(lang, key),
            ))
            .on_hover_text(label(lang, "ui-pdf-side-show-hint"))
            .clicked()
        {
            msg(out, PdfMsg::ShowSide(side));
            ui.close();
        }
    }
}

/// Draws the Copy selection button, enabled only when some text is selected.
fn copy_button(view: &PdfView, lang: &LangState, ui: &mut egui::Ui) {
    let words = view
        .text
        .as_ref()
        .map(|t| t.words.as_slice())
        .unwrap_or(&[]);
    let text = selected_text(words, &view.selection);
    let button = ui
        .add_enabled(
            !text.is_empty(),
            egui::Button::new(label(lang, "ui-pdf-copy-selection")),
        )
        .on_hover_text(label(lang, "ui-pdf-copy-selection-hint"));
    if button.clicked() {
        ui.ctx().copy_text(text);
    }
}
