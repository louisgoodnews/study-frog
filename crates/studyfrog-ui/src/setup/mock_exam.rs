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

/// Handle a mock-exam message. The files, the dialog and the finish call their own modules by value; the rest are
/// applied in place.
pub fn update(state: State, msg: MockExamMsg) -> (State, Vec<Effect>) {
    match msg {
        MockExamMsg::Open => open::open(state),
        MockExamMsg::OpenSlides => open::open_slides(state),
        MockExamMsg::Slides(result) => (open::slides_listed(state, result), Vec::new()),
        MockExamMsg::FromSlide(path) => open::from_slide(state, path),
        MockExamMsg::FormatModal(m) => format_modal::update(state, m),
        MockExamMsg::Finish => finish::finish(state),
        m => {
            let mut state = state;
            let fx = apply::apply(&mut state, m);
            (state, fx)
        }
    }
}

fn with_ui(state: State, ui: Option<MockExamUi>) -> State {
    State {
        rehearse: Box::new(crate::setup::Rehearse {
            mock: ui,
            ..(*state.rehearse).clone()
        }),
        ..state
    }
}
