//! Grading a mock exam (STORY-0187, STORY-0207): objective formats grade deterministically while open
//! questions, calculations, and case scenarios use the local model or keyword fallback. Pure.

use studyfrog_agent::exam_grade::{Ask, grade_answer, is_counted, share_met};
use studyfrog_rehearsal::curriculum_build::AnswerKey;
use studyfrog_rehearsal::exam_answer::{
    ExamAnswer, blank_answer, format_answer_text, format_expected_text, grade_objective,
};
use studyfrog_rehearsal::exam_format::ExamItemFormat;
use studyfrog_rehearsal::grade::{ExamResult, exam_result};
use studyfrog_rehearsal::mock_exam::{MockExam, all_questions};
use super::MockExamUi;

mod default_pass_mark;
mod counted_possible;

pub use default_pass_mark::*;
pub use counted_possible::*;
