#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The format comparison in the run engine (STORY-0260): items are presented in their seeded assignment, the first try
//! is logged with its format and time, and the delayed recall once, after the scheduler's due date. Off by default.

#[path = "../analytics_common/mod.rs"]
mod analytics_common;
#[path = "../format_run_common/mod.rs"]
mod format_run_common;
use analytics_common::*;
use format_run_common::outcomes;
use std::collections::{HashMap, HashSet};
use studyfrog_core::format_compare::{ComparedFormat, compared_format_name, presented_format};
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input};
use studyfrog_rehearsal::session::{ItemPhase, Session, current_item, session_new};
use studyfrog_rehearsal::step::step;
use studyfrog_service::create::IdSource;
use studyfrog_service::day::day_from;
use studyfrog_service::format_compare::{run_formats_of, set_format_comparison};
use studyfrog_service::rating_timing::RatingTiming;
use studyfrog_service::rehearse::{record_step, start_run, step_context};
use studyfrog_service::session::{VaultSession, current_settings};
use studyfrog_store::format_compare::load_assignments;

mod now_ms;
mod the_first_try_is_logged_per_item_with_its_format_and_time;

use now_ms::*;
