//! The action row above the pages: turn, move, delete with its confirmation, undo, start over, and add a file.

use eframe::egui;

use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};

use super::send;

/// The row of page actions: turn and move the chosen page, delete it with a confirmation, undo,
/// start over, and add another PDF.
pub(super) fn actions(a: &Arrange, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        let some = a.selected.is_some();
        for (label, msg) in [
            ("Turn left", ArrangeMsg::Rotate(-90)),
            ("Turn right", ArrangeMsg::Rotate(90)),
            ("Move earlier", ArrangeMsg::Move(-1)),
            ("Move later", ArrangeMsg::Move(1)),
        ] {
            if ui
                .add_enabled(some && !a.busy, egui::Button::new(label))
                .on_hover_text("Arranges the pages this way.")
                .clicked()
            {
                send(out, msg);
            }
        }
        if a.confirm_delete {
            ui.label(
                egui::RichText::new("Take this page out of the new file? Undo brings it back.")
                    .strong(),
            );
            if ui
                .add_enabled(!a.busy, egui::Button::new("Delete it"))
                .on_hover_text("Takes the chosen page out of the new file.")
                .clicked()
            {
                send(out, ArrangeMsg::Delete);
            }
            if ui
                .button("Keep it")
                .on_hover_text("Keeps the chosen page.")
                .clicked()
            {
                send(out, ArrangeMsg::KeepPage);
            }
        } else if ui
            .add_enabled(some && !a.busy, egui::Button::new("Delete page"))
            .on_hover_text("Asks you to confirm before the chosen page is taken out.")
            .clicked()
        {
            send(out, ArrangeMsg::AskDelete);
        }
        ui.separator();
        if ui
            .add_enabled(!a.undo.is_empty(), egui::Button::new("Undo"))
            .on_hover_text("Undoes the last change.")
            .clicked()
        {
            send(out, ArrangeMsg::Undo);
        }
        if ui
            .button("Start over")
            .on_hover_text("Starts again from the beginning.")
            .clicked()
        {
            send(out, ArrangeMsg::Reset);
        }
        if ui
            .button("Add a PDF ...")
            .on_hover_text("Adds a PDF file here.")
            .clicked()
        {
            send(out, ArrangeMsg::AddFile);
        }
    });
}
