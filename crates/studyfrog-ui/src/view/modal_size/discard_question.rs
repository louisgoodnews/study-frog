use super::*;

/// 'Discard what you wrote?' pop-up window shown over the Create dialog when closing a dirty form.
pub(in super::super) fn discard_question(ctx: &egui::Context, out: &mut Vec<Msg>) {
    egui::Window::new("Discard what you wrote?")
        .order(egui::Order::Tooltip)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            let warning = crate::theme::palette_of(ui).warning;
            ui.colored_label(warning, "It will be lost.");
            ui.horizontal(|ui| {
                if ui
                    .button("Keep editing")
                    .on_hover_text("Goes back to editing without discarding.")
                    .clicked()
                {
                    out.push(Msg::Modal(ModalMsg::KeepEditing));
                }
                if ui
                    .button("Discard")
                    .on_hover_text("Throws away the changes and closes.")
                    .clicked()
                {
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
