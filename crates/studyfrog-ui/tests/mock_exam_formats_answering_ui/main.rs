#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Headless egui_kittest suite for answering all 6 mock exam item formats (STORY-0207).

#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use eframe::egui::Key;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_rehearsal::curriculum_build::{AnswerKey, GeneratedQuestion, assemble};
use studyfrog_rehearsal::exam_answer::ExamAnswer;
use studyfrog_rehearsal::exam_format::{ExamItemFormat, default_format_mix};
use studyfrog_service::exam_gen::Generated;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::mock_exam::answer::init_answers;
use studyfrog_ui::setup::mock_exam::{MockExamMsg, MockExamUi};
use studyfrog_ui::state::Screen;

mod answering_widgets_accept_text_gaps_radio_and_checkbox_input;
mod q_base;
#[allow(unused_imports)]
use answering_widgets_accept_text_gaps_radio_and_checkbox_input::*;

use q_base::*;
