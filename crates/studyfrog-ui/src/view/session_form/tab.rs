//! The session form of the calendar: the heading, the fields, and the save and cancel buttons.

use super::*;
use crate::model::ui_language::label;

/// Draw the form for a new or existing session.
pub fn draw(state: &State, f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let heading_key = if f.editing.is_some() {
        "calendar-session-edit-heading"
    } else {
        "calendar-session-new-heading"
    };
    ui.heading(label(lang, heading_key));
    kind_row(f, ui, out);
    field(
        ui,
        out,
        &label(lang, "calendar-homework-form-title"),
        &f.title,
        FormEdit::Title,
    );
    if let Some(text) = date_field(
        ui,
        &label(lang, "calendar-session-date"),
        &f.date,
        today_of(state),
    ) {
        edit(out, FormEdit::Date(text));
    }
    field(
        ui,
        out,
        &label(lang, "calendar-session-time"),
        &f.time,
        FormEdit::Time,
    );
    field(
        ui,
        out,
        &label(lang, "calendar-session-duration"),
        &f.duration,
        FormEdit::Duration,
    );
    stack_picker(state, f.stack, ui, out);
    repeat_rows(f, ui, out);
    reminder_row(f, ui, out);
    field(
        ui,
        out,
        &label(lang, "calendar-homework-form-notes"),
        &f.notes,
        FormEdit::Notes,
    );
    if let Some(e) = &state.planner.form_error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "calendar-session-save"))
            .on_hover_text(label(lang, "calendar-session-save-hint"))
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::Save));
        }
        if ui
            .button(label(lang, "calendar-timetable-cancel"))
            .on_hover_text(label(lang, "calendar-timetable-cancel-hint"))
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::CloseForm));
        }
    });
}
