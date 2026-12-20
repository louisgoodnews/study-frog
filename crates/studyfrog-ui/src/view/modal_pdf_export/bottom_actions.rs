use super::*;

/// Draws the bottom row of the PDF export dialog: Cancel, and the Export PDF button, which is enabled once a destination is set and runs on Enter.
pub(in super::super) fn bottom_actions(form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let cancel = ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.");
        cancel.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Cancel PDF export"));
        if cancel.clicked() {
            out.push(Msg::Modal(ModalMsg::Close));
        }

        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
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
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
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
