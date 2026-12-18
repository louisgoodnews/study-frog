//! Unit and integration tests for multiple-choice distractor exam view and automated grading.

use eframe::egui;
use studyfrog_rehearsal::distractor::MultipleChoiceQuestion;
use studyfrog_ui::view::exam_mcq::{
    McqMsg, McqState, mcq_load_question, mcq_select_choice, mcq_submit_or_next, new_mcq_state,
    render_mcq_view, update_mcq,
};

mod sample_question;
mod test_render_mcq_view_active_question;
#[allow(unused_imports)]
use test_render_mcq_view_active_question::*;

use sample_question::*;
