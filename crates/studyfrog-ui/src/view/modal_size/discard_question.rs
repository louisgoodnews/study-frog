use super::*;

/// 'Discard what you wrote?' banner shown when closing a dirty Create dialog.
pub(in super::super) fn discard_question(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let warning = crate::theme::palette_of(ui).warning;
    ui.add_space(6.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.colored_label(warning, "Discard what you wrote? It will be lost.");
        ui.horizontal(|ui| {
            let keep = ui
                .button("Keep editing")
                .on_hover_text("Goes back to editing without discarding.");
            if keep.clicked() {
                out.push(Msg::Modal(ModalMsg::KeepEditing));
            }
            let disc = ui
                .button("Discard")
                .on_hover_text("Throws away the changes and closes.");
            if disc.clicked() {
                out.push(Msg::Modal(ModalMsg::Discard));
            }
        });
    });
}

/// Non-blocking complexity hint shown when a WIP draft exceeds the user's retained average (EPIC-077).
pub(in super::super) fn complexity_banner(warning: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let color = crate::theme::palette_of(ui).warning;
    ui.add_space(4.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color, warning);
            if ui
                .small_button("Dismiss")
                .on_hover_text("Hides this complexity hint for the current draft.")
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::DismissComplexityWarning));
            }
        });
    });
}
