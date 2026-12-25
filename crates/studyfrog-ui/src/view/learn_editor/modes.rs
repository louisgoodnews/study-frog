//! The learn-mode editor's stored modes list and the name field of the open mode.

use eframe::egui::{self, RichText};

use crate::learn_editor::{LearnEditor, LearnMsg};
use crate::msg::Msg;
use crate::view::games::ui_text;

use super::send;

/// The list of stored modes, with a button that starts a new one and a mark on the open mode.
pub(super) fn stored(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new(ui_text("ui-editor-learn-stored")).strong());
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(ui_text("ui-editor-learn-new-mode"))
            .on_hover_text(ui_text("ui-editor-learn-new-mode-hint"))
            .clicked()
        {
            send(out, LearnMsg::NewMode);
        }
        for file in &e.modes {
            let open = e.file.as_deref() == Some(file.as_str());
            if ui.selectable_label(open, file).clicked() {
                send(out, LearnMsg::Pick(file.clone()));
            }
        }
    });
    if e.modes.is_empty() {
        ui.weak(ui_text("ui-editor-learn-none-saved"));
    }
}

/// The name field of the open mode.
pub(super) fn name_row(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut name = e.graph.name.clone();
    ui.horizontal(|ui| {
        ui.label(ui_text("ui-editor-learn-name"));
        if ui
            .add(egui::TextEdit::singleline(&mut name).desired_width(260.0))
            .changed()
        {
            send(out, LearnMsg::Name(name.clone()));
        }
    });
}
