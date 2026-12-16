//! The groups of the settings screen: familiarity, import and export, replay and answer comparison.

use super::*;

/// A heading for a group of settings, then a redesign card that holds its controls.
pub(super) fn card_section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    kit::section(ui, title);
    home_hero::card_spanning(ui, add);
}

/// Whether the app records how long items are viewed.
pub(super) fn view_tracking(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    card_section(ui, "Familiarity", |ui| {
        let mut on = !state.app.views_untracked;
        if ui
            .checkbox(&mut on, "Record how long I look at items")
            .changed()
        {
            out.push(Msg::Vault(MsgVault::SetTrackViews(on)));
        }
        ui.weak("Used to tell how familiar you are with an item. Only the time and the item are stored, on this computer, and they are part of backups.");
    });
}

/// Import and export of the library or a stack.
pub(super) fn transfer(_: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    card_section(ui, "Import and export", |ui| {
        ui.weak("Write the library or a stack as JSON, CSV or Markdown, or read a file, an Anki package or an Obsidian vault, with a preview first.");
        ui.horizontal(|ui| {
            for (label, tab) in [
                ("Export…", crate::transfer_ui::Tab::Export),
                ("Import…", crate::transfer_ui::Tab::Import),
            ] {
                if ui
                    .button(label)
                    .on_hover_text("Opens the transfer dialog on this tab.")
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
    card_section(ui, "Answer comparison", |ui| {
        ui.horizontal(|ui| {
            for (engine, label) in [
                (AnswerEngine::Auto, "Language model when installed"),
                (AnswerEngine::Words, "Word matching only"),
            ] {
                if ui
                    .selectable_label(state.app.answer_engine == engine, label)
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::SetAnswerEngine(engine)));
                }
            }
        });
        ui.weak("A high match means similar wording or meaning, not that the facts are right.");
        crate::view::settings_choice::grading_row(state, ui, out);
        let p =
            studyfrog_rehearsal::reading::reading_params(state.app.reading_wpm, &state.app.reading);
        ui.label(format!(
            "Reading suggestions: fast is under {} % of the expected time, slow is over {} %, answers under {} words are ignored.",
            p.fast_percent, p.slow_percent, p.min_words
        ));
        ui.weak(
            "Change reading_fast_percent, reading_slow_percent and reading_min_words in app.toml.",
        );
    });
}
