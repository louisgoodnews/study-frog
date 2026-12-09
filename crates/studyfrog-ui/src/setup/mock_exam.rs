//! The mock exam from a folder's notes or a lecture PDF (STORY-0186, STORY-0187, STORY-0207). Pure.

pub mod answer;
mod apply;
pub mod clock;
mod finish;
pub mod format_modal;
pub mod grading;
mod open;
mod save;
mod types;

pub use types::{ExamSource, MockExamEffect, MockExamMsg, MockExamUi, SlideChoice};

use crate::effect::Effect;
use crate::state::State;

/// Default question count for mock exam generation.
pub const EXAM_QUESTIONS: usize = 10;

/// Handle a mock-exam message in place. Every message changes the state and returns its effects.
pub fn update(state: &mut State, msg: MockExamMsg) -> Vec<Effect> {
    match msg {
        MockExamMsg::Open => open::open(state),
        MockExamMsg::OpenSlides => open::open_slides(state),
        MockExamMsg::Slides(result) => {
            open::slides_listed(state, result);
            Vec::new()
        }
        MockExamMsg::FromSlide(path) => open::from_slide(state, path),
        MockExamMsg::Finish => finish::finish(state),
        m => apply::apply(state, m),
    }
}

/// Sets the open exam's panel state (`None` closes it).
fn with_ui(state: &mut State, ui: Option<MockExamUi>) {
    state.rehearse.mock = ui;
}
