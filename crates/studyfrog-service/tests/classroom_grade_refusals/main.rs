#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0292: grading refusals (before turn-in, regrading, wrong owner, unknown task) and group grading.

#[path = "../classroom_common/mod.rs"]
mod classroom_common;
#[path = "../classroom_work_common/mod.rs"]
mod classroom_work_common;
use classroom_common::*;
use classroom_work_common::*;
use std::cell::RefCell;
use studyfrog_agent::lecture_grade::GRADE_MAX;
use studyfrog_core::classroom::Owner;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_grade::grade_submission;
use studyfrog_service::classroom_submit::turn_in;
use studyfrog_service::classroom_task::{Assignees, assign_task};
use studyfrog_service::classroom_turns::start_session;

mod a_group_answer_is_graded_for_its_group_only;
mod grading_before_turn_in_is_refused_with_no_model_call;
