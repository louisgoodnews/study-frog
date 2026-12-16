//! The second card of the homework dialog: the checklist, the notes, Save and Cancel, and the delete confirmation.

use eframe::egui::{self, RichText};

use crate::homework_form::HomeworkForm;
use crate::homework_msg::HomeworkMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;

/// The checklist and notes fields, the error, Save and Cancel, and delete for an existing item.
pub(super) fn checklist_and_actions(
    state: &State,
    form: &HomeworkForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.set_width(ui.available_width());
    ui.label("Checklist (one step per line)");
    let mut steps = form.checklist.clone();
    if ui
        .add(
            egui::TextEdit::multiline(&mut steps)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        )
        .changed()
    {
        out.push(Msg::Homework(HomeworkMsg::Edit(
            crate::homework_form::HomeworkEdit::Checklist(steps),
        )));
    }
    ui.label("Notes");
    let mut notes = form.notes.clone();
    if ui
        .add(
            egui::TextEdit::multiline(&mut notes)
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        )
        .changed()
    {
        out.push(Msg::Homework(HomeworkMsg::Edit(
            crate::homework_form::HomeworkEdit::Notes(notes),
        )));
    }
    if let Some(e) = &state.planner.homework_ui.error {
        ui.label(RichText::new(e).italics());
    }
    ui.horizontal(|ui| {
        if kit::primary_button(ui, "Save")
            .on_hover_text("Saves this homework item.")
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::Save));
        }
        if kit::quiet_button(ui, "Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::Close));
        }
    });
    if let Some(id) = form.existing {
        delete_row(state, id, ui, out);
    }
}

/// Delete for an existing item: first a button, then a confirmation that names what goes.
fn delete_row(state: &State, id: studyfrog_core::uid::Uid, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !state.planner.homework_ui.confirm_delete {
        if kit::quiet_button(ui, "Delete item")
            .on_hover_text("Asks you to confirm before this item is deleted.")
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::AskDelete));
        }
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new("Delete this item? It cannot be undone.").strong());
        if kit::primary_button(ui, "Delete it")
            .on_hover_text("Deletes this homework item for good.")
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::Delete(id)));
        }
        if kit::quiet_button(ui, "Keep it")
            .on_hover_text("Keeps this item.")
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::KeepItem));
        }
    });
}
