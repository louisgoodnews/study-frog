//! The end of an exam: the percentage, the grade badge, passed or not, and a review of every item with the
//! written answer, the reference and the score (`docs/specs/exam-mode.md`, section 7).
mod rest;
use rest::*;

use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_core::exam::{ExamResult, grade_badge, grade_words};
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;
use studyfrog_service::exam::exam_items;

use crate::exam_ui::{answer_of, answers};
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::summary::verdict_label;
use crate::view::{gradient_panel, home_hero, kit};

/// The height of the heading's gradient panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// Heading, the result banner, the review and the diary prompt.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::summary::shortcuts(run, ui, out);
    egui::ScrollArea::vertical()
        .id_salt("exam-result-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let stopped = run.session.run.state == RunState::Aborted;
            headline(stopped, ui, out);
            banner(run, stopped, ui);
            ui.weak("An exam never changes your review schedule.");
            ui.add_space(4.0);
            kit::section(ui, "Review");
            for item in exam_items(&run.session.queue) {
                item_card(run, item, ui);
            }
            ui.add_space(4.0);
            crate::view::run_diary_prompt::draw(state, run, ui, out);
        });
}

/// The heading on the gradient panel, with the Back button beside it.
fn headline(stopped: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            let title = if stopped {
                "Exam stopped"
            } else {
                "Exam finished"
            };
            ui.label(
                RichText::new(title)
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if kit::primary_button(ui, "Back to setup")
                    .on_hover_text("Goes back to the setup of the run.")
                    .clicked()
                {
                    out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
                }
            });
        });
    });
}

/// Draws the result card of a finished exam run, or of one that was stopped early.
fn banner(run: &RunView, stopped: bool, ui: &mut egui::Ui) {
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if stopped {
            ui.label("You stopped the exam, so it is not graded. Your answers are kept in the run's history.");
        } else if let Some(r) = &run.exam.result {
            result_banner(r, ui);
        } else if let Some(e) = &run.exam.error {
            ui.label(format!("The exam could not be graded: {e}"));
        } else {
            let given = answers(run).len();
            let scored = run.scores.len() + run.exam.unscored.len();
            ui.label(
                RichText::new("Grading…")
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
            ui.weak(format!("{scored} of {given} answers compared"));
        }
    });
}
