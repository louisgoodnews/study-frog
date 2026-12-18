#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0238 and TASK-0239: the exam run screen keeps its rules and the result screen shows the grade.

use studyfrog_ui::msg::MsgRehearsal;
#[path = "../common/mod.rs"]
mod common;
#[path = "../exam_common/mod.rs"]
mod exam_common;
use common::views::{assert_all_named, harness};
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use exam_common::*;
use studyfrog_core::exam::ExamGrade;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::session::current_item;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exam_ui::ExamMsg;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;

mod the_exam_screen_has_an_answer_field_and_no_way_to_skip_peek_or_rate;
mod the_result_screen_shows_percent_grade_pass_and_the_review;
#[allow(unused_imports)]
use the_exam_screen_has_an_answer_field_and_no_way_to_skip_peek_or_rate::*;
#[allow(unused_imports)]
use the_result_screen_shows_percent_grade_pass_and_the_review::*;
