#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Classroom assignments, part 1 (EPIC-068, TASK-0294): the panel's tasks and status, the group thread,
//! the drafted answer and its Turn in, and the refusals. Work runs through the real worker and service with
//! the fake transport; no network and no real model.

use classroom_common::{
    chat_harness, classroom, group_task, online, open, solo_task, started, stored_turns,
};
use common::flow::send;
use egui_kittest::kittest::Queryable;
use studyfrog_core::classroom::Owner;
use studyfrog_core::classroom_status::{WorkStatus, submission_for, task_status};
use studyfrog_ui::classroom_types::ClassroomMsg;
use studyfrog_ui::msg::Msg;
#[path = "../classroom_common/mod.rs"]
mod classroom_common;
#[path = "../common/mod.rs"]
mod common;

mod a_blank_draft_or_a_task_outside_the_users_work_is_refused_before_any_effect;
mod the_panel_lists_solo_and_group_tasks_with_status_badges_and_rosters;
#[allow(unused_imports)]
use a_blank_draft_or_a_task_outside_the_users_work_is_refused_before_any_effect::*;
#[allow(unused_imports)]
use the_panel_lists_solo_and_group_tasks_with_status_badges_and_rosters::*;
