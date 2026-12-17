#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The job editor's state (STORY-0151): opening reads the jobs, edits make the form dirty, a save asks for a checked
//! write, and a successful save reads the jobs again.

use studyfrog_service::scripting::config::Access;
use studyfrog_service::scripting::jobs::JobRow;
use studyfrog_ui::console_ui::jobs::{JobsEffect, JobsMsg, Loaded};
use studyfrog_ui::console_ui::{ConsoleEffect, ConsoleMsg};
use studyfrog_ui::{effect::Effect, modal::Modal, state::State};
#[path = "../common/mod.rs"]
mod common;
use common::jobs::update;

mod a_new_job_needs_a_name_and_a_script_and_is_added_switched_on;
mod job;
#[allow(unused_imports)]
use a_new_job_needs_a_name_and_a_script_and_is_added_switched_on::*;

use job::*;
