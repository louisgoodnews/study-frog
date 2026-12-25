//! The find box of the PDF toolbar: the query text, its focus, and how many pages hold the text.

use eframe::egui::{self, TextEdit};

use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::view::help::{tr, tr_count_args};

use super::msg;

/// The find box: it sends the query as it changes, and shows how many pages hold the text.
pub(super) fn search(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>, requested: bool) {
    let mut text = view.query.clone();
    let label = tr("ui-pdf-find-hint");
    let field = ui
        .add(
            TextEdit::singleline(&mut text)
                .hint_text(label.as_str())
                .desired_width(160.0),
        )
        .on_hover_text(crate::view::tips::with_key(
            &tr("ui-pdf-find-tooltip"),
            "Ctrl+F or /",
        ));
    if crate::view::search_focus::focus_field(
        ui.ctx(),
        &field,
        crate::view::search_focus::PDF_FIND,
        view.query.chars().count(),
        requested,
    ) {
        crate::view::search_focus::taken(out, crate::view::search_focus::PDF_FIND);
    }
    field.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::TextInput,
            true,
            crate::view::search_focus::named(&label),
        )
    });
    if text != view.query {
        msg(out, PdfMsg::Query(text));
    }
    if view.query.trim().is_empty() {
        return;
    }
    ui.weak(tr_count_args(
        "ui-pdf-preview-pages",
        "n",
        view.found.len(),
        &[],
    ));
}
