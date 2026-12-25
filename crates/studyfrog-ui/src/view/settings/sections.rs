//! The groups of the settings screen: familiarity, import and export, replay and answer comparison.

use super::*;
use crate::model::ui_language::{label, label_args};

/// A heading for a group of settings, then a redesign card that holds its controls.
pub(super) fn card_section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    kit::section(ui, title);
    home_hero::card_spanning(ui, add);
}

/// Whether the app records how long items are viewed.
pub(super) fn view_tracking(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    card_section(ui, &label(lang, "ui-settings-fam-title"), |ui| {
        let mut on = !state.app.views_untracked;
        if ui
            .checkbox(&mut on, label(lang, "ui-settings-fam-track-views"))
            .changed()
        {
            out.push(Msg::Vault(MsgVault::SetTrackViews(on)));
        }
        home_hero::prose(ui, label(lang, "ui-settings-fam-track-note"));
    });
}

/// Import and export of the library or a stack.
pub(super) fn transfer(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    card_section(ui, &label(lang, "ui-settings-transfer-title"), |ui| {
        home_hero::prose(ui, label(lang, "ui-settings-transfer-note"));
        ui.horizontal(|ui| {
            for (key, tab) in [
                (
                    "ui-settings-transfer-export",
                    crate::transfer_ui::Tab::Export,
                ),
                (
                    "ui-settings-transfer-import",
                    crate::transfer_ui::Tab::Import,
                ),
            ] {
                if ui
                    .button(label(lang, key))
                    .on_hover_text(label(lang, "ui-settings-transfer-hint"))
                    .clicked()
                {
                    let open = crate::transfer_ui::TransferMsg::Open(tab, None);
                    out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(open)));
                }
            }
        });
    });
}

/// Whether familiarity improves the predictions on the user's history.
pub(super) fn replay(state: &State, ui: &mut egui::Ui, _out: &mut Vec<Msg>) {
    crate::view::settings_replay::draw(state, ui);
}

/// How typed answers are compared, and the thresholds that turn reading time into suggestions.
pub(super) fn answer_comparison(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    card_section(ui, &label(lang, "ui-settings-answer-title"), |ui| {
        ui.horizontal(|ui| {
            for (engine, key) in [
                (AnswerEngine::Auto, "ui-settings-answer-engine-auto"),
                (AnswerEngine::Words, "ui-settings-answer-engine-words"),
            ] {
                if ui
                    .selectable_label(state.app.answer_engine == engine, label(lang, key))
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::SetAnswerEngine(engine)));
                }
            }
        });
        home_hero::prose(ui, label(lang, "ui-settings-answer-note"));
        crate::view::settings_choice::grading_row(state, ui, out);
        let p =
            studyfrog_rehearsal::reading::reading_params(state.app.reading_wpm, &state.app.reading);
        let fast = p.fast_percent.to_string();
        let slow = p.slow_percent.to_string();
        let min = p.min_words.to_string();
        home_hero::measured(ui, |ui| {
            ui.label(label_args(
                lang,
                "ui-settings-answer-reading-summary",
                &[("fast", &fast), ("slow", &slow), ("min", &min)],
            ));
        });
        home_hero::prose(ui, label(lang, "ui-settings-answer-reading-note"));
    });
}
