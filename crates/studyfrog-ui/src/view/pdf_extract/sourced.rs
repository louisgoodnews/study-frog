//! The list of items made from this PDF in the extract panel, each one a link that opens it.
use eframe::egui;
use studyfrog_md::ulid::parse_ulid;

use crate::msg::{Msg, MsgBrowse};
use crate::pdf_types::PdfView;

/// The "Made from this PDF" list: one link per item, or a note that there are none yet.
pub(super) fn sourced(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    ui.strong("Made from this PDF");
    if view.sourced.is_empty() {
        ui.weak("Nothing yet.");
    }
    for item in &view.sourced {
        let page = item
            .page
            .map_or(String::new(), |p| format!("page {} - ", p + 1));
        let Some(uid) = parse_ulid(&item.uid) else {
            continue;
        };
        if ui
            .link(format!("{page}{}", item.title))
            .on_hover_text("Opens this item.")
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
        }
    }
}
