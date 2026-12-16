//! The toolbar above the learn canvas: the Canvas heading, the Connect and Delete buttons, and a hint.
use eframe::egui;

use crate::learn_editor::{LearnEditor, LearnMsg};
use crate::msg::Msg;

use super::send;

/// The Canvas heading, the Connect and Delete selected buttons, and a hint for what a click does now.
pub(super) fn draw_toolbar(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(egui::RichText::new("Canvas").strong());
    ui.horizontal(|ui| {
        if ui
            .selectable_label(e.connecting, "Connect")
            .on_hover_text("While this is on, click one step and then another to draw a wire between them. The condition is the one chosen in the form.")
            .clicked()
        {
            send(out, LearnMsg::ToggleConnect);
        }
        if ui
            .add_enabled(
                e.selected.is_some() || e.selected_wire.is_some(),
                egui::Button::new("Delete selected"),
            )
            .on_hover_text("Removes the selected wire, or else the selected step with its wires.")
            .clicked()
        {
            send(out, LearnMsg::DeleteSelected);
        }
        let hint = if e.connecting {
            match e.from.is_empty() {
                true => "Click the step the wire starts from.".to_owned(),
                false => format!("From {}: click the step the wire ends at.", e.from),
            }
        } else if e.selected_wire.is_some() {
            "The wire is selected. Delete selected removes it.".to_owned()
        } else {
            "Click empty space to add a step. Drag a step to move it.".to_owned()
        };
        ui.weak(hint);
    });
}
