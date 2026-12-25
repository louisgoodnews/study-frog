//! The answer part of the exam card: one answer field and "Submit and lock answer". No show-answer, skip,
//! marks or ratings (`docs/specs/exam-mode.md`, section 7).
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::case_study::CaseStudyItem;
use studyfrog_rehearsal::input::Action;

use crate::exam_ui::answers;
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::run_update::awaiting_reveal;
use crate::setup::case::CaseMsg;
use crate::setup::case::run::exam_choice::{case_of, submit_text};
use crate::view::games::{ui_text, ui_text_args};
use crate::view::kit;
use crate::view::widgets::text_field;

/// The lines that show a case study's decision and options as text, then how to answer. The card draws the
/// options as checkboxes (`case_question`); these lines are the plain-text form of the same case.
pub fn case_lines(case: &CaseStudyItem) -> Vec<String> {
    let mut lines = vec![case.decision_prompt.trim().to_owned()];
    lines.extend(case.options.iter().map(|o| format!("- {}", o.trim())));
    lines.push(ui_text("games-exam-case-instruction"));
    lines
}

/// The decision of a case study and its options, above the answer: each option is ticked, not read (BUG-0071).
/// Ticking sends `CaseMsg::RunPick`; the justification field follows in `controls`.
pub fn case_question(run: &RunView, case: &CaseStudyItem, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new(case.decision_prompt.trim()).strong());
    for (i, option) in case.options.iter().enumerate() {
        let mut on = run.case_run.picks.get(i).copied().unwrap_or(false);
        if ui.checkbox(&mut on, option.trim()).changed() {
            out.push(Msg::Case(CaseMsg::RunPick(i, on)));
        }
    }
    ui.add_space(6.0);
}

/// The answer field and the submit button. A case's answer is its justification: the choice is ticked above.
/// A choice item (`choosing`) is answered with its options, which carry their own submit button, so only the
/// progress line is left here.
pub fn controls(run: &RunView, choosing: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !awaiting_reveal(run) {
        return;
    }
    if choosing {
        progress(run, ui);
        return;
    }
    let (label, hint) = if case_of(run).is_some() {
        (
            ui_text("games-your-justification"),
            ui_text("games-exam-justification-hint"),
        )
    } else {
        (
            ui_text("speech-answer-label"),
            ui_text("games-exam-answer-hint"),
        )
    };
    if let Some(text) = text_field(ui, &label, &run.answer, &hint, 4) {
        out.push(Msg::Rehearsal(MsgRehearsal::AnswerEdited(text)));
    }
    let locked = submit_text(run);
    let ready = !locked.trim().is_empty();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let submit = ui
            .add_enabled_ui(ready, |ui| {
                kit::primary_button(ui, &ui_text("games-exam-submit"))
                    .on_hover_text(ui_text("games-exam-submit-hint"))
            })
            .inner;
        if submit.clicked() {
            out.push(Msg::Rehearsal(MsgRehearsal::RunAction(
                Action::SubmitAnswer(locked),
            )));
        }
        progress(run, ui);
    });
    if !ready {
        ui.weak(ui_text("games-exam-cannot-skip"));
    }
}

/// How many items are answered so far.
fn progress(run: &RunView, ui: &mut egui::Ui) {
    let done = answers(run).len().to_string();
    let total = run.session.queue.len().to_string();
    ui.weak(ui_text_args(
        "games-exam-progress",
        &[("done", &done), ("total", &total)],
    ));
}

#[cfg(test)]
mod tests;
