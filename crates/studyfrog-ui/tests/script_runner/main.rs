#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The runner's steps with an injected clock (STORY-0132): a scheduled job starts in its minute and
//! only once, an event starts its jobs but not the job whose end it reports, a running job is not
//! started twice, and the command line, environment and policy of a run.
#![cfg(unix)]

#[path = "../common/mod.rs"]
mod common;
#[path = "../control_common/mod.rs"]
mod control_common;
use control_common::*;
use studyfrog_config::paths::app_paths;
use studyfrog_core::civil::{LocalTime, date_new, local_to_utc};
use studyfrog_service::scripting::config::Access;
use studyfrog_service::scripting::due::Ticker;
use studyfrog_ui::control_events::bus_new;
use studyfrog_ui::script_launch::{Launch, access_policy, command_for};
use studyfrog_ui::script_runner::{Runner, child_pause, event_step, scheduler_step, start};

mod a_run_gets_its_socket_its_job_and_the_event_in_its_environment;
mod runner;
