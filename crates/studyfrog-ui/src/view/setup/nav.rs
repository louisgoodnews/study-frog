//! The Back and Next buttons of the run setup, and the buttons that open a game, a drill or an editor from its
//! first step.
use eframe::egui;

use super::start::{count_hint, start_button};
use crate::model::ui_language::label;
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::SetupStep;
use crate::state::State;
use crate::view::kit;

/// Go to a step of the setup.
pub(super) fn go(out: &mut Vec<Msg>, step: SetupStep) {
    out.push(Msg::Rehearsal(MsgRehearsal::SetupStep(step)));
}

/// The row of buttons at the foot of the screen: Back, the step's own buttons, Next or Start, then the count.
pub(super) fn navigation(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let step = state.rehearse.step;
    // Wraps rather than running past the window edge, so the item count stays in view.
    ui.horizontal_wrapped(|ui| {
        back_button(state, step, ui, out);
        if step == SetupStep::What {
            what_buttons(state, ui, out);
        }
        match step {
            SetupStep::What => {
                if next(
                    state,
                    ui,
                    "setup-next-configure-button",
                    "setup-next-configure-hint",
                ) {
                    go(out, SetupStep::How);
                }
            }
            SetupStep::How => {
                if next(
                    state,
                    ui,
                    "setup-next-review-button",
                    "setup-next-review-hint",
                ) {
                    go(out, SetupStep::Review);
                }
            }
            SetupStep::Review => start_button(state, ui, out),
        }
        count_hint(state, ui);
    });
}

/// A primary Next button with its hint; true when it was clicked.
fn next(state: &State, ui: &mut egui::Ui, button: &str, hint: &str) -> bool {
    kit::primary_button(ui, &label(&state.lang, button))
        .on_hover_text(label(&state.lang, hint))
        .clicked()
}

/// Back, on the second and third steps; the first has none.
fn back_button(state: &State, step: SetupStep, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let previous = match step {
        SetupStep::What => return,
        SetupStep::How => SetupStep::What,
        SetupStep::Review => SetupStep::How,
    };
    if ui
        .button(label(&state.lang, "setup-back-button"))
        .on_hover_text(label(&state.lang, "setup-back-hint"))
        .clicked()
    {
        go(out, previous);
    }
}

/// A quiet button with its hint; true when it was clicked.
fn quiet(state: &State, ui: &mut egui::Ui, button: &str, hint: &str) -> bool {
    kit::quiet_button(ui, &label(&state.lang, button))
        .on_hover_text(label(&state.lang, hint))
        .clicked()
}

/// The games, drills and editors that open from the first step.
fn what_buttons(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if quiet(state, ui, "setup-mock-exam-button", "setup-mock-exam-hint") {
        out.push(Msg::MockExam(crate::setup::mock_exam::MockExamMsg::Open));
    }
    if quiet(state, ui, "setup-mock-pdf-button", "setup-mock-pdf-hint") {
        out.push(Msg::MockExam(
            crate::setup::mock_exam::MockExamMsg::OpenSlides,
        ));
    }
    if quiet(state, ui, "setup-learn-button", "setup-learn-hint") {
        out.push(Msg::Learn(crate::learn_editor::LearnMsg::Open));
    }
    if quiet(state, ui, "setup-math-button", "setup-math-hint") {
        out.push(Msg::Math(crate::setup::math::MathMsg::Open));
    }
    if quiet(state, ui, "setup-case-button", "setup-case-hint") {
        out.push(Msg::Case(crate::setup::case::CaseMsg::Open));
    }
    if quiet(state, ui, "setup-memory-button", "setup-memory-hint") {
        out.push(Msg::Memory(crate::setup::memory::MemoryMsg::Start));
    }
}
