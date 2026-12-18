//! The graded exam (STORY-0187, STORY-0207): totals, format/topic breakdowns, explicit multi-select rule,
//! and per-question review across all 6 item formats.

use eframe::egui::{self, RichText};
use studyfrog_agent::rubric_eval::KEYWORD_CAVEAT;
use studyfrog_rehearsal::exam_answer::MULTI_SELECT_RULE;
use studyfrog_rehearsal::exam_format::{ExamItemFormat, format_label};
use studyfrog_rehearsal::grade::{grade_label, is_passing};
use crate::msg::Msg;
use crate::setup::mock_exam::MockExamMsg;
use crate::setup::mock_exam::grading::{
    Graded, GradingEngine, breakdown, breakdown_by_format, total,
};
use crate::theme::palette_of;
use crate::view::{home_hero, kit};

mod engine_line;
mod breakdown_card;

pub use engine_line::*;
pub(super) use breakdown_card::*;
