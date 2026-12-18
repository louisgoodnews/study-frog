//! The end of an exam: the percentage, the grade badge, passed or not, and a review of every item with the
//! written answer, the reference and the score (`docs/specs/exam-mode.md`, section 7).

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

mod header_height;
mod score_pill;

pub use header_height::*;
pub(super) use score_pill::*;
