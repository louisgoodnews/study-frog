#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)] // a measurement: prints its timings
//! Measurements on a large vault (STORY-0177): the first-review lookup that starts a new card's
//! difficulty, and the rating of a new card with it on and off. Ignored by default, because it writes
//! a vault of `STUDYFROG_LARGE_N` cards (default 20,000) with ten reviews each in the temp directory.
//! Run: `cargo test -p studyfrog-service --test large_vault_perf -- --ignored --nocapture`.

use rusqlite::params;
use std::fs;
use std::time::Instant;
use studyfrog_core::event::{EventKind as RunEventKind, RunEvent};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunState;
use studyfrog_core::settings::{VaultSettings, vault_settings_default};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_rehearsal::input::StepOutput;
use studyfrog_service::rehearse::{RatingTiming, StepContext, record_step};
use studyfrog_service::schedule::observed_difficulties;
use studyfrog_service::session::open_vault;
use studyfrog_store::first_timing::first_review_timings;

mod a_large_vault_keeps_the_starting_difficulty_cheap;
mod day;

use day::*;
