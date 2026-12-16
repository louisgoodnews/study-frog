//! The two helpers of the session form: a queued edit and a labelled text field.

use super::*;

/// Queues one edit of the session form as a planner message.
pub(super) fn edit(out: &mut Vec<Msg>, e: FormEdit) {
    out.push(Msg::Plan(PlanMsg::Form(e)));
}

/// A labelled text field of the session form that queues an edit when its text changes.
pub(super) fn field(
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    label: &str,
    value: &str,
    make: fn(String) -> FormEdit,
) {
    if let Some(text) = text_field(ui, label, value, "", 1) {
        edit(out, make(text));
    }
}
