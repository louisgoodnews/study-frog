#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The mock exam from a lecture PDF and the model (STORY-0186, STORY-0187, STORY-0207).

#[path = "../common/mod.rs"]
mod common;
use common::mock_exam::update;
use studyfrog_service::exam_gen::generate;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal_types::Modal;
use studyfrog_ui::setup::mock_exam::format_modal::FormatModalMsg;
use studyfrog_ui::setup::mock_exam::{ExamSource, MockExamEffect, MockExamMsg, SlideChoice};
use studyfrog_ui::state::{Selection, State};

mod finishing_with_no_model_grades_by_the_keyword_check_at_once;
mod notes;
#[allow(unused_imports)]
use finishing_with_no_model_grades_by_the_keyword_check_at_once::*;

use notes::*;
