//! The grading-scheme selector for choice questions on the settings screen (STORY-0231).

use eframe::egui::Ui;
use studyfrog_core::choice_grading::ChoiceGrading;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgVault};
use crate::state::State;

/// The three schemes, each with its label key and tooltip key.
const SCHEMES: [(ChoiceGrading, &str, &str); 3] = [
    (
        ChoiceGrading::AllOrNothing,
        "ui-settings-choice-all-or-nothing",
        "ui-settings-choice-all-or-nothing-hint",
    ),
    (
        ChoiceGrading::Zapechelnyuk,
        "ui-settings-choice-zapechelnyuk",
        "ui-settings-choice-zapechelnyuk-hint",
    ),
    (
        ChoiceGrading::CountPartial,
        "ui-settings-choice-count-partial",
        "ui-settings-choice-count-partial-hint",
    ),
];

/// The row that chooses how choice questions earn credit.
pub fn grading_row(state: &State, ui: &mut Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.label(label(lang, "ui-settings-choice-heading"));
    ui.horizontal(|ui| {
        for (scheme, label_key, tip_key) in SCHEMES {
            let selected = state.app.choice_grading == scheme;
            if ui
                .selectable_label(selected, label(lang, label_key))
                .on_hover_text(label(lang, tip_key))
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::SetChoiceGrading(scheme)));
            }
        }
    });
}
