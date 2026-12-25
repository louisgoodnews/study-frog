//! The toolbar above the learn canvas: the Canvas heading, the Connect and Delete buttons, and a hint.
use eframe::egui;

use crate::learn_editor::{LearnEditor, LearnMsg};
use crate::msg::Msg;
use crate::view::games::{ui_text, ui_text_args};

use super::send;

/// The Canvas heading, the Connect and Delete selected buttons, and a hint for what a click does now.
pub(super) fn draw_toolbar(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(egui::RichText::new(ui_text("ui-editor-learn-canvas-heading")).strong());
    ui.horizontal(|ui| {
        if ui
            .selectable_label(e.connecting, ui_text("ui-editor-learn-canvas-connect"))
            .on_hover_text(ui_text("ui-editor-learn-canvas-connect-hint"))
            .clicked()
        {
            send(out, LearnMsg::ToggleConnect);
        }
        if ui
            .add_enabled(
                e.selected.is_some() || e.selected_wire.is_some(),
                egui::Button::new(ui_text("ui-editor-learn-canvas-delete")),
            )
            .on_hover_text(ui_text("ui-editor-learn-canvas-delete-hint"))
            .clicked()
        {
            send(out, LearnMsg::DeleteSelected);
        }
        let hint = if e.connecting {
            match e.from.is_empty() {
                true => ui_text("ui-editor-learn-canvas-hint-start"),
                false => ui_text_args("ui-editor-learn-canvas-hint-end", &[("from", &e.from)]),
            }
        } else if e.selected_wire.is_some() {
            ui_text("ui-editor-learn-canvas-hint-wire")
        } else {
            ui_text("ui-editor-learn-canvas-hint-default")
        };
        ui.weak(hint);
    });
}
