//! The format of a session (STORY-0259): flip, typed answer, exam or match, and the cloze-only choice. Every
//! format is a retrieval format, and the choice is stored with the run's row (or, for a match round, with
//! the round's run once it ends).
use eframe::egui;
use studyfrog_core::run::RunMode;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::SetupEdit;
use crate::state::State;

/// The key of what a match round is, as the setup states it.
const MATCH_RULES: &str = "setup-match-rules";

/// The formats, each with its label key.
const MODES: [(RunMode, &str); 4] = [
    (RunMode::Flip, "setup-mode-flip"),
    (RunMode::Answer, "setup-mode-answer"),
    (RunMode::Exam, "setup-mode-exam"),
    (RunMode::Match, "setup-mode-match"),
];

/// Pushes a setup edit onto the output as a rehearsal message.
fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// The format row, the cloze choice and the match drill button.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    ui.label(label(lang, "setup-format-label"));
    ui.horizontal_wrapped(|ui| {
        for (mode, key) in MODES {
            if ui
                .selectable_label(form.mode == mode, label(lang, key))
                .clicked()
            {
                edit(out, SetupEdit::Mode(mode));
            }
        }
        if ui
            .button(label(lang, "setup-match-drill-button"))
            .on_hover_text(label(lang, "setup-match-drill-hint"))
            .clicked()
        {
            out.push(Msg::Match(crate::match_ui::MatchMsg::StartFromVault));
        }
    });
    if matches!(form.mode, RunMode::Flip | RunMode::Answer) {
        let mut cloze = form.cloze_only;
        if ui
            .checkbox(&mut cloze, label(lang, "setup-cloze-checkbox"))
            .on_hover_text(label(lang, "setup-cloze-hint"))
            .changed()
        {
            edit(out, SetupEdit::ClozeOnly(cloze));
        }
    }
    if form.mode == RunMode::Match {
        ui.weak(label(lang, MATCH_RULES));
    }
}
