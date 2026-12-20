use super::*;

/// Draws the Delete item dialog for the named item, with its confirm and cancel buttons.
pub(in super::super) fn delete_item_dialog(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.strong("Delete item");
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
    ui.add_space(8.0);
    ui.label(format!(
        "Move \"{title}\" to the trash? You can restore it from the trash for 30 days."
    ));
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let del = egui::Button::new(RichText::new("Delete").color(ui.visuals().error_fg_color));
        if ui
            .add(del)
            .on_hover_text("Moves it to the trash, after you confirm.")
            .clicked()
        {
            send(out, ModalMsg::Close);
            out.push(Msg::Editor(MsgEditor::Edit(
                crate::msg::EditAction::ConfirmDelete,
            )));
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            send(out, ModalMsg::Close);
        }
    });
}
