//! The source row of an item made from a PDF page: a jump button, or a link that opens the page.
use eframe::egui;

use crate::editor::Editor;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;

/// An item made from a PDF page links back to it or offers a 1-click jump button.
pub(super) fn source_link(lang: &LangState, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(source) = studyfrog_md::extra::extra_value(&e.doc, "source") else {
        return;
    };
    if crate::view::pdf_split::jump_button(&source, ui, out) {
        return;
    }
    let (path, page) = studyfrog_store::pdf_notes::split_source(&source);
    if !path.to_lowercase().ends_with(".pdf") {
        ui.label(label_args(
            lang,
            "ui-items-props-source",
            &[("source", &source)],
        ));
        return;
    }
    let text = page.map_or_else(
        || label_args(lang, "ui-items-props-open-source", &[("path", path)]),
        |p| {
            label_args(
                lang,
                "ui-items-props-open-source-page",
                &[("path", path), ("page", &(p + 1).to_string())],
            )
        },
    );
    if ui
        .link(text)
        .on_hover_text(label(lang, "ui-items-props-open-source-hint"))
        .clicked()
    {
        out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Open(
            path.to_owned(),
            page.unwrap_or(0),
        )));
    }
}
