//! Format-specific mock exam answering controls (STORY-0207).

use crate::msg::Msg;
use crate::run_clock::mmss;
use crate::setup::mock_exam::{MockExamMsg, MockExamUi};
use crate::theme::palette_of;
use crate::view::{home_hero, kit};
use eframe::egui::{self, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_rehearsal::exam_answer::{ExamAnswer, choice_tag};
use studyfrog_rehearsal::exam_format::{ExamItemFormat, format_label};
use studyfrog_rehearsal::mock_exam::{ExamQuestion, all_questions};
use studyfrog_rehearsal::mock_timer::{TimerStatus, timer_status};

mod draw_gaps;
mod timer_line;

pub(super) use draw_gaps::*;
pub use timer_line::*;
