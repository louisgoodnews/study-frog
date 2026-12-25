use super::*;
use crate::model::ui_language::label;
use crate::view::help::tr;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;

/// Localised name of a priority level.
fn priority_label(p: Priority) -> String {
    tr(match p {
        Priority::Lowest => "ui-items-priority-lowest",
        Priority::Low => "ui-items-priority-low",
        Priority::Medium => "ui-items-priority-medium",
        Priority::High => "ui-items-priority-high",
        Priority::Highest => "ui-items-priority-highest",
    })
}

/// Localised name of a difficulty level.
fn difficulty_label(d: Difficulty) -> String {
    tr(match d {
        Difficulty::Easy => "ui-items-mark-word-easy",
        Difficulty::Medium => "ui-items-mark-word-medium",
        Difficulty::Difficult => "ui-items-mark-word-difficult",
    })
}

/// Draws the priority choice of the create form.
pub(in super::super) fn priority_choice(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use studyfrog_core::priority::PRIORITIES;
    let names: Vec<(Priority, String)> = PRIORITIES
        .iter()
        .map(|p| (*p, priority_label(*p)))
        .collect();
    let priorities: Vec<(Priority, &str)> = names.iter().map(|(p, s)| (*p, s.as_str())).collect();
    if let Some(p) = choice(
        ui,
        &tr("ui-items-props-priority-label"),
        (f.priority, &priorities),
    ) {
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
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        priority_choice(f, ui, out);
        let diff_names: Vec<(Difficulty, String)> = DIFFICULTIES
            .iter()
            .map(|d| (*d, difficulty_label(*d)))
            .collect();
        let levels: Vec<(_, &str)> = diff_names.iter().map(|(d, s)| (*d, s.as_str())).collect();
        if let Some(d) = choice(
            ui,
            &label(lang, "ui-items-props-difficulty-label"),
            (f.difficulty, &levels),
        ) {
            send(out, ModalMsg::SetDifficulty(d));
        }
    });
    if let Some(t) = crate::view::widgets::text_field(
        ui,
        &label(lang, "ui-modals-tags"),
        &f.tags,
        &label(lang, "ui-modals-tags-hint"),
        1,
    ) {
        send(out, ModalMsg::Edit(Field::Tags, t));
    }
    due_fields(state, f, ui, out);
}
