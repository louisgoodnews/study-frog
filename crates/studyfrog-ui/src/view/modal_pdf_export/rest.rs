use super::*;

/// Draws the checkboxes for the title page, the table of contents and the page numbers.
pub(in crate::view::modal_pdf_export) fn checkboxes_row(
    form: &PdfExportState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
pub(in crate::view::modal_pdf_export) fn destination_row(
    form: &PdfExportState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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

/// Draws the bottom row of the PDF export dialog: Cancel, and the Export PDF button, which is enabled once a destination is set and runs on Enter.
pub(in crate::view::modal_pdf_export) fn bottom_actions(
    form: &PdfExportState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        let cancel = ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.");
        cancel.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Cancel PDF export"));
        if cancel.clicked() {
            out.push(Msg::Modal(ModalMsg::Close));
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let can_export = !form.busy && !form.destination.trim().is_empty();
            let label = if form.busy {
                "Exporting…"
            } else {
                "Export PDF"
            };
            let submit = ui
                .add_enabled(can_export, egui::Button::new(label))
                .on_hover_text("Exports the PDF with these settings.");
            submit.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Export PDF"));
            if (submit.clicked() || (ui.input(|i| i.key_pressed(Key::Enter)) && can_export))
                && !form.busy
            {
                send(out, PdfExportMsg::Submit);
            }
        });
    });
}

/// Draw the PDF export dialog.
pub fn draw(state: &State, form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Export to PDF")
                .strong()
                .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
        );
        ui.label(
            RichText::new(format!("({})", target_label(state, &form.target))).color(p.text_weak),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });

    ui.add_space(12.0);
    options_row(form, ui, out);
    ui.add_space(8.0);
    checkboxes_row(form, ui, out);
    ui.add_space(8.0);
    destination_row(form, ui, out);

    if let Some(status) = &form.status {
        ui.add_space(4.0);
        ui.label(RichText::new(status).color(p.accent));
    }

    ui.add_space(12.0);
    super::super::modal_pdf_preview::draw_preview(form, ui);

    ui.add_space(16.0);
    bottom_actions(form, ui, out);
}
