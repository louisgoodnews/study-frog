//! The list of items made from this PDF in the extract panel, each one a link that opens it.
use eframe::egui;
use studyfrog_md::ulid::parse_ulid;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{Msg, MsgBrowse};
use crate::pdf_types::PdfView;

/// The "Made from this PDF" list: one link per item, or a note that there are none yet.
pub(super) fn sourced(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    ui.strong(label(lang, "ui-pdf-sourced-heading"));
    if view.sourced.is_empty() {
        ui.weak(label(lang, "ui-pdf-sourced-empty"));
    }
    for item in &view.sourced {
        let text = item.page.map_or_else(
            || item.title.clone(),
            |p| {
                let page = (p + 1).to_string();
                label_args(
                    lang,
                    "ui-pdf-sourced-item-page",
                    &[("page", &page), ("title", &item.title)],
                )
            },
        );
        let Some(uid) = parse_ulid(&item.uid) else {
            continue;
        };
        if ui
            .link(text)
            .on_hover_text(label(lang, "ui-pdf-sourced-open-hint"))
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
        }
    }
}
