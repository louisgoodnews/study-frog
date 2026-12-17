#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Classroom screen (TASK-0293): the session form, the role-badged lecture chat and its controls.
//! Model turns run through the real worker and service, with a fake transport and no network.

use classroom_common::{asked, chat_harness, classroom, connect, french, started, teacher_reply};
use common::flow::{opened, send};
use egui_kittest::kittest::Queryable;
use studyfrog_core::classroom::{SourceKind, SourceRef};
use studyfrog_service::classroom_task::Assignees;
use studyfrog_ui::classroom_types::{ClassroomEffect, ClassroomMsg};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::msg::Msg;
#[path = "../classroom_common/mod.rs"]
mod classroom_common;
#[path = "../common/mod.rs"]
mod common;

mod the_form_refuses_a_start_without_a_source_or_a_model;
mod the_lecture_controls_ask_the_right_effect_for_each_button;
#[allow(unused_imports)]
use the_form_refuses_a_start_without_a_source_or_a_model::*;
#[allow(unused_imports)]
use the_lecture_controls_ask_the_right_effect_for_each_button::*;
