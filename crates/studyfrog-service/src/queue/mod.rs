//! Building a run from the library and the stored schedule.

use crate::day::DayWindow;
use crate::expiry::{expired_stacks, today_of, without_expired};
use crate::fam_all::reference_familiarities;
use crate::queue_data::StackSchedules;
use crate::settings::{params_for, scheduler_for};
use rusqlite::Connection;
use std::collections::HashMap;
use studyfrog_core::plan::{Order, RunPlan};
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::queue::build::build_queue;
use studyfrog_rehearsal::queue::candidate::{Budget, Budgets, Candidate};
use studyfrog_store::error::StoreError;
use studyfrog_store::overview::{IndexedItem, load_indexed_items};
use studyfrog_store::schedule::Scheduled;
use studyfrog_store::schedule_stacks::load_stack_schedules;
use studyfrog_store::settings::{daily_counts, stack_limits};
use studyfrog_store::stack_scope::stack_homes;

mod merged;
mod new_run;

pub use merged::*;
pub use new_run::*;
