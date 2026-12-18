use super::*;

/// Draws the priority choice of the create form.
pub(in super::super) fn priority_choice(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use studyfrog_core::priority::{PRIORITIES, Priority, priority_name};
    let priorities: Vec<(Priority, &str)> =
        PRIORITIES.iter().map(|p| (*p, priority_name(*p))).collect();
    if let Some(p) = choice(ui, "Priority", (f.priority, &priorities)) {
        send(out, ModalMsg::SetPriority(p));
    }
}

/// Draws the metadata fields of the create form: the difficulty, priority and related fields.
pub(in super::super) fn metadata_fields(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    use studyfrog_core::event::difficulty_name;
    ui.horizontal_wrapped(|ui| {
        priority_choice(f, ui, out);
        let levels: Vec<(_, &str)> = DIFFICULTIES
            .iter()
            .map(|d| (*d, difficulty_name(*d)))
            .collect();
        if let Some(d) = choice(ui, "Difficulty", (f.difficulty, &levels)) {
            send(out, ModalMsg::SetDifficulty(d));
        }
    });
    if let Some(t) = crate::view::widgets::text_field(ui, "Tags", &f.tags, "comma separated", 1) {
        send(out, ModalMsg::Edit(Field::Tags, t));
    }
    due_fields(state, f, ui, out);
}
