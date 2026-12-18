use super::*;

/// Pushes a PDF export message, wrapped as a PDF message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: PdfExportMsg) {
    out.push(Msg::Pdf(PdfMsg::Export(m)));
}

/// Returns the label of what is exported: the item title, the stack, the whole library, or the number of selected items.
pub(in super::super) fn target_label(state: &State, target: &ExportTarget) -> String {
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
pub(in super::super) fn chip(ui: &mut egui::Ui, selected: bool, label: &str, acc_name: &str) -> bool {
    let r = ui.selectable_label(selected, label);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, acc_name));
    r.clicked()
}

/// Draws the row of export options as chips: page size and margins.
pub(in super::super) fn options_row(form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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

/// Draws the checkboxes for the title page, the table of contents and the page numbers.
pub(in super::super) fn checkboxes_row(form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        let mut tp = form.options.title_page;
        let r1 = ui.checkbox(&mut tp, "Title page");
        r1.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, "Include title page"));
        if r1.changed() {
            send(out, PdfExportMsg::SetTitlePage(tp));
        }

        let mut toc = form.options.table_of_contents;
        let r2 = ui.checkbox(&mut toc, "Table of contents");
        r2.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, "Include table of contents"));
        if r2.changed() {
            send(out, PdfExportMsg::SetToc(toc));
        }

        let mut num = form.options.page_numbers;
        let r3 = ui.checkbox(&mut num, "Page numbers");
        r3.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, "Include page numbers"));
        if r3.changed() {
            send(out, PdfExportMsg::SetPageNumbers(num));
        }

        let mut ans = form.options.show_answers;
        let r4 = ui.checkbox(&mut ans, "Card/question answers");
        r4.widget_info(|| {
            WidgetInfo::labeled(Role::CheckBox, true, "Include card and question answers")
        });
        if r4.changed() {
            send(out, PdfExportMsg::SetShowAnswers(ans));
        }
    });
}

/// Draws the destination field for the PDF with its Browse button, sending edits and the browse request.
pub(in super::super) fn destination_row(form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let text = form.destination.clone();
        if let Some(t) = text_field(ui, "Destination file (.pdf)", &text, "", 1) {
            send(out, PdfExportMsg::EditDestination(t));
        }
        let b = ui
            .button("Browse…")
            .on_hover_text("Opens a dialog to pick a file or folder.");
        b.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Browse for destination file"));
        if b.clicked() {
            send(out, PdfExportMsg::BrowseDestination);
        }
    });
}
