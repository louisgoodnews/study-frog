//! The second card of the homework dialog: the checklist, the notes, Save and Cancel, and the delete confirmation.

use eframe::egui::{self, RichText};

use crate::homework_form::HomeworkForm;
use crate::homework_msg::HomeworkMsg;
use crate::model::ui_language::label;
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
    let lang = &state.lang;
    ui.set_width(ui.available_width());
    ui.label(label(lang, "calendar-homework-form-checklist"));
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
    ui.label(label(lang, "calendar-homework-form-notes"));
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
        if kit::primary_button(ui, &label(lang, "calendar-timetable-save"))
            .on_hover_text(label(lang, "calendar-homework-form-save-hint"))
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::Save));
        }
        if kit::quiet_button(ui, &label(lang, "calendar-timetable-cancel"))
            .on_hover_text(label(lang, "calendar-timetable-cancel-hint"))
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
    let lang = &state.lang;
    if !state.planner.homework_ui.confirm_delete {
        if kit::quiet_button(ui, &label(lang, "calendar-homework-form-delete-ask"))
            .on_hover_text(label(lang, "calendar-homework-form-delete-ask-hint"))
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::AskDelete));
        }
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(label(lang, "calendar-homework-form-delete-confirm-text")).strong());
        if kit::primary_button(ui, &label(lang, "calendar-homework-form-delete-confirm"))
            .on_hover_text(label(lang, "calendar-homework-form-delete-confirm-hint"))
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::Delete(id)));
        }
        if kit::quiet_button(ui, &label(lang, "calendar-homework-form-keep"))
            .on_hover_text(label(lang, "calendar-homework-form-keep-hint"))
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::KeepItem));
        }
    });
}
