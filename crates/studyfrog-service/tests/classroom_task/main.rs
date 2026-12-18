#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0291: the teacher sets solo and group tasks with a fake model. Covers persistence of the
//! prompt, rubric and assignees, the fallback when the reply does not parse, and the refusals that
//! make no model call.

#[path = "../classroom_common/mod.rs"]
mod classroom_common;
use classroom_common::*;
use std::cell::RefCell;
use studyfrog_agent::lecture_prompt::PromptMessage;
use studyfrog_core::classroom::AssignmentKind;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_task::{Assignees, assign_task};
use studyfrog_service::create::IdSource;
use studyfrog_service::session::ServiceError;

mod a_reply_that_does_not_parse_gives_the_fixed_fallback_task;
mod task_json;

use task_json::task_json;
use task_json::*;
