//! The PDF export dialog view with layout options, live preview, and file destination picker.
mod rest;
pub use rest::*;

use eframe::egui::{self, Key, RichText, Role, WidgetInfo};
use studyfrog_pdf::write::PageSize;
use studyfrog_service::pdf_export::ExportTarget;

use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::pdf_export_types::{
    PdfExportMsg, PdfExportState, margins_narrow, margins_normal, margins_wide,
};
use crate::pdf_types::PdfMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::widgets::text_field;

/// Pushes a PDF export message, wrapped as a PDF message, onto the output.
fn send(out: &mut Vec<Msg>, m: PdfExportMsg) {
    out.push(Msg::Pdf(PdfMsg::Export(m)));
}

/// Returns the label of what is exported: the item title, the stack, the whole library, or the number of selected items.
fn target_label(state: &State, target: &ExportTarget) -> String {
    match target {
        ExportTarget::SingleItem(uid) => {
            let title = state
                .library
                .items
                .iter()
                .find(|i| i.uid == *uid)
                .map(|i| i.row.title.as_str())
                .unwrap_or("item");
            format!("Item: {title}")
        }
        ExportTarget::Stack(folder) => {
            if folder.is_empty() {
                "Entire Library".to_string()
            } else {
                format!("Stack: {folder}")
            }
        }
        ExportTarget::Selection(uids) => {
            format!("{} items selected", uids.len())
        }
    }
}

/// Draws a selectable chip with its accessible name and returns whether it was clicked.
fn chip(ui: &mut egui::Ui, selected: bool, label: &str, acc_name: &str) -> bool {
    let r = ui.selectable_label(selected, label);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, acc_name));
    r.clicked()
}

/// Draws the row of export options as chips: page size and margins.
fn options_row(form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Page size:");
        if chip(
            ui,
            form.options.page_size == PageSize::A4,
            "A4",
            "Page size: A4",
        ) {
            send(out, PdfExportMsg::SetPageSize(PageSize::A4));
        }
        if chip(
            ui,
            form.options.page_size == PageSize::Letter,
            "US Letter",
            "Page size: US Letter",
        ) {
            send(out, PdfExportMsg::SetPageSize(PageSize::Letter));
        }

        ui.add_space(16.0);
        ui.label("Margins:");
        let m = &form.options.margins;
        if chip(ui, m.top == 54.0, "Normal", "Margins: Normal 54 points") {
            send(out, PdfExportMsg::SetMargins(margins_normal()));
        }
        if chip(ui, m.top == 36.0, "Narrow", "Margins: Narrow 36 points") {
            send(out, PdfExportMsg::SetMargins(margins_narrow()));
        }
        if chip(ui, m.top == 72.0, "Wide", "Margins: Wide 72 points") {
            send(out, PdfExportMsg::SetMargins(margins_wide()));
        }

        ui.add_space(16.0);
        ui.label("Font size:");
        for sz in [9.0, 10.0, 11.0, 12.0] {
            let label = format!("{sz:.0} pt");
            let name = format!("Font size: {sz:.0} points");
            if chip(ui, (form.options.font_size - sz).abs() < 0.1, &label, &name) {
                send(out, PdfExportMsg::SetFontSize(sz));
            }
        }
    });
}
