use super::*;
use crate::model::ui_language::{LangState, label, label_args};

#[path = "send_rows.rs"]
mod send_rows;
pub(in super::super) use send_rows::{checkboxes_row, destination_row};

/// Pushes a PDF export message, wrapped as a PDF message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: PdfExportMsg) {
    out.push(Msg::Pdf(PdfMsg::Export(m)));
}

/// Returns the label of what is exported: the item title, the stack, the whole library, or the number of selected items.
pub(in super::super) fn target_label(
    state: &State,
    target: &ExportTarget,
    lang: &LangState,
) -> String {
    match target {
        ExportTarget::SingleItem(uid) => {
            let fallback = label(lang, "ui-pdf-export-item-fallback");
            let title = state
                .library
                .items
                .iter()
                .find(|i| i.uid == *uid)
                .map_or(fallback.as_ref(), |i| i.row.title.as_str());
            label_args(lang, "ui-pdf-export-target-item", &[("title", title)])
        }
        ExportTarget::Stack(folder) => {
            if folder.is_empty() {
                label(lang, "ui-pdf-export-target-library").into_owned()
            } else {
                label_args(lang, "ui-pdf-export-target-stack", &[("folder", folder)])
            }
        }
        ExportTarget::Selection(uids) => {
            let count = uids.len().to_string();
            label_args(lang, "ui-pdf-export-target-selection", &[("count", &count)])
        }
    }
}

/// Draws a selectable chip with its accessible name and returns whether it was clicked.
pub(in super::super) fn chip(
    ui: &mut egui::Ui,
    selected: bool,
    label_text: &str,
    acc_name: &str,
) -> bool {
    let r = ui.selectable_label(selected, label_text);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, acc_name));
    r.clicked()
}

/// Draws the row of export options as chips: page size and margins.
pub(in super::super) fn options_row(
    form: &PdfExportState,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "ui-pdf-export-page-size"));
        if chip(
            ui,
            form.options.page_size == PageSize::A4,
            &label(lang, "ui-pdf-export-size-a4"),
            &label(lang, "ui-pdf-export-size-a4-a11y"),
        ) {
            send(out, PdfExportMsg::SetPageSize(PageSize::A4));
        }
        if chip(
            ui,
            form.options.page_size == PageSize::Letter,
            &label(lang, "ui-pdf-export-size-letter"),
            &label(lang, "ui-pdf-export-size-letter-a11y"),
        ) {
            send(out, PdfExportMsg::SetPageSize(PageSize::Letter));
        }

        ui.add_space(16.0);
        ui.label(label(lang, "ui-pdf-export-margins"));
        let m = &form.options.margins;
        if chip(
            ui,
            m.top == 54.0,
            &label(lang, "ui-pdf-export-margins-normal"),
            &label(lang, "ui-pdf-export-margins-normal-a11y"),
        ) {
            send(out, PdfExportMsg::SetMargins(margins_normal()));
        }
        if chip(
            ui,
            m.top == 36.0,
            &label(lang, "ui-pdf-export-margins-narrow"),
            &label(lang, "ui-pdf-export-margins-narrow-a11y"),
        ) {
            send(out, PdfExportMsg::SetMargins(margins_narrow()));
        }
        if chip(
            ui,
            m.top == 72.0,
            &label(lang, "ui-pdf-export-margins-wide"),
            &label(lang, "ui-pdf-export-margins-wide-a11y"),
        ) {
            send(out, PdfExportMsg::SetMargins(margins_wide()));
        }

        ui.add_space(16.0);
        ui.label(label(lang, "ui-pdf-export-font-size"));
        for sz in [9.0, 10.0, 11.0, 12.0] {
            let sz_text = format!("{sz:.0}");
            let chip_label = label_args(lang, "ui-pdf-export-font-pt", &[("size", &sz_text)]);
            let name = label_args(lang, "ui-pdf-export-font-pt-a11y", &[("size", &sz_text)]);
            if chip(
                ui,
                (form.options.font_size - sz).abs() < 0.1,
                &chip_label,
                &name,
            ) {
                send(out, PdfExportMsg::SetFontSize(sz));
            }
        }
    });
}
