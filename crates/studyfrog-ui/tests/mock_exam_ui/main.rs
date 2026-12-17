#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The mock exam from notes (STORY-0186, STORY-0207): format modal confirmation, showing, and saving.

#[path = "../common/mod.rs"]
mod common;
use common::mock_exam::update;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::exam_answer::ExamAnswer;
use studyfrog_rehearsal::exam_format::ExamItemFormat;
use studyfrog_service::exam_gen::generate;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal_types::Modal;
use studyfrog_ui::setup::mock_exam::format_modal::FormatModalMsg;
use studyfrog_ui::setup::mock_exam::{EXAM_QUESTIONS, ExamSource, MockExamEffect, MockExamMsg};
use studyfrog_ui::state::{Selection, State};

mod an_unwritten_exam_earns_nothing;
mod notes;
#[allow(unused_imports)]
use an_unwritten_exam_earns_nothing::*;

use notes::*;
