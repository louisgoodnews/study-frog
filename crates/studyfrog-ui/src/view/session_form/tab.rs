//! The session form of the calendar: the heading, the fields, and the save and cancel buttons.

use super::*;

/// Draw the form for a new or existing session.
pub fn draw(state: &State, f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.heading(if f.editing.is_some() {
        "Edit entry"
    } else {
        "New entry"
    });
    kind_row(f, ui, out);
    field(ui, out, "Title", &f.title, FormEdit::Title);
    if let Some(text) = date_field(ui, "Date (YYYY-MM-DD)", &f.date, today_of(state)) {
        edit(out, FormEdit::Date(text));
    }
    field(ui, out, "Time (HH:MM)", &f.time, FormEdit::Time);
    field(
        ui,
        out,
        "Duration (minutes)",
        &f.duration,
        FormEdit::Duration,
    );
    stack_picker(state, f.stack, ui, out);
    repeat_rows(f, ui, out);
    reminder_row(f, ui, out);
    field(ui, out, "Notes", &f.notes, FormEdit::Notes);
    if let Some(e) = &state.planner.form_error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    ui.horizontal(|ui| {
        if ui
            .button("Save entry")
            .on_hover_text("Saves this diary entry.")
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::Save));
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::CloseForm));
        }
    });
}
