//! The bar above the table: the Filters menu, saving a filter, and the actions on the selected rows.

mod filters;
mod menus;
pub use self::filters::filters_menu;
use self::menus::menus;
use self::menus::{delete, tags};
use eframe::egui;
use studyfrog_service::bulk::BulkEdit;

use crate::library_bulk::BulkMsg;
use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;

/// Pushes a bulk library message onto the output.
fn send(out: &mut Vec<Msg>, m: BulkMsg) {
    out.push(Msg::Library(LibraryMsg::Bulk(m)));
}

/// Sends a bulk edit to apply to the selected library items.
fn apply(out: &mut Vec<Msg>, edit: BulkEdit) {
    send(out, BulkMsg::Apply(edit));
}

/// The actions on the selected rows, and Undo for the last change.
pub fn bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lib = &state.library;
    let lang = &state.lang;
    if lib.undo.is_some()
        && ui
            .button(label(lang, "library-bulk-undo").as_ref())
            .on_hover_text(label(lang, "library-bulk-undo-hint").into_owned())
            .clicked()
    {
        send(out, BulkMsg::Undo);
    }
    if lib.selected.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        let n = lib.selected.len();
        let count = n.to_string();
        ui.label(label_args(
            lang,
            "library-bulk-selected",
            &[("count", &count)],
        ));
        menus(state, ui, out);
        tags(state, ui, out);
        if ui
            .button(label(lang, "library-bulk-export-pdf").as_ref())
            .on_hover_text(label(lang, "library-bulk-export-pdf-hint").into_owned())
            .clicked()
        {
            out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Export(
                crate::pdf_export_types::PdfExportMsg::Open(
                    studyfrog_service::pdf_export::ExportTarget::Selection(
                        lib.selected.iter().copied().collect(),
                    ),
                ),
            )));
        }
        if (2..=4).contains(&n)
            && ui
                .button(label(lang, "library-bulk-contrast").as_ref())
                .on_hover_text(label(lang, "library-bulk-contrast-hint").into_owned())
                .clicked()
        {
            let picked = lib.selected.iter().copied().collect();
            out.push(crate::contrast::msg(crate::contrast::ContrastMsg::Open(
                picked,
            )));
        }
        delete(state, ui, out);
        if ui
            .button(label(lang, "library-bulk-clear").as_ref())
            .on_hover_text(label(lang, "library-bulk-clear-hint").into_owned())
            .clicked()
        {
            send(out, BulkMsg::SelectAll(false));
        }
    });
}
