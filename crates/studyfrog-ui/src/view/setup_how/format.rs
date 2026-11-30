//! The format of a session (STORY-0259): flip, typed answer, exam or match, and the cloze-only choice. Every
//! format is a retrieval format, and the choice is stored with the run's row (or, for a match round, with
//! the round's run once it ends).
use eframe::egui;
use studyfrog_core::run::RunMode;

use crate::msg::{Msg, MsgRehearsal};
use crate::setup::{SetupEdit, SetupForm};

/// What a match round is, as the setup states it.
pub const MATCH_RULES: &str = "Match: the pairs of your items, shown as tiles to join in pairs. Each pair counts \
     as a rating in your history; it does not change your review schedule.";

fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// The format row, the cloze choice and the match drill button.
pub fn draw(form: &SetupForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label("How");
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [
            (RunMode::Flip, "Flip cards"),
            (RunMode::Answer, "Type answers"),
            (RunMode::Exam, "Exam"),
            (RunMode::Match, "Match"),
        ] {
            if ui.selectable_label(form.mode == mode, label).clicked() {
                edit(out, SetupEdit::Mode(mode));
            }
        }
        if ui
            .button("Match Mode Drill")
            .on_hover_text("Starts a match drill.")
            .clicked()
        {
            out.push(Msg::Match(crate::match_ui::MatchMsg::StartFromVault));
        }
    });
    if matches!(form.mode, RunMode::Flip | RunMode::Answer) {
        let mut cloze = form.cloze_only;
        if ui
            .checkbox(&mut cloze, "Cloze cards only (items with gaps)")
            .on_hover_text("Runs only the items whose text has {{c1::gaps}}.")
            .changed()
        {
            edit(out, SetupEdit::ClozeOnly(cloze));
        }
    }
    if form.mode == RunMode::Match {
        ui.weak(MATCH_RULES);
    }
}
