#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Stack settings in action: SM-2, retention overrides, scheduler switches and daily budgets.

#[path = "../common/mod.rs"]
mod common;
use common::{DAY, NOW, build, drive, env_with, reload, script, started};
use std::fs;
use studyfrog_core::plan::{plan_sequential, plan_spaced};
use studyfrog_core::review::Rating::{Again, Easy, Good};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::schedule::{load_mem_state, load_reviews, load_sm2_state};

mod daily_new_limit_is_spent_per_day_and_not_by_practice_runs;
mod sm2;

use sm2::*;
