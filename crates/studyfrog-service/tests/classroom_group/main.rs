#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0291: simulated teammates add contributions to the group thread before the group turns in,
//! with a fake model. Covers what the teammates see, what is stored, and the refusals: a solo task,
//! an unknown group, a group that already turned in, and a refused provider.

#[path = "../classroom_common/mod.rs"]
mod classroom_common;
use classroom_common::*;
use std::cell::RefCell;
use studyfrog_agent::lecture_prompt::PromptMessage;
use studyfrog_core::classroom::{ClassroomError, GradeReport, Owner};
use studyfrog_core::classroom_ops::append_turn;
use studyfrog_core::classroom_work::{record_grade, submit};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_group::group_contributions;
use studyfrog_service::classroom_task::{Assignees, assign_task};
use studyfrog_service::create::IdSource;
use studyfrog_service::session::{ServiceError, VaultSession};
use studyfrog_store::classroom_store::update_session;

mod a_remote_provider_without_consent_sends_no_teammate_text;
mod say;
