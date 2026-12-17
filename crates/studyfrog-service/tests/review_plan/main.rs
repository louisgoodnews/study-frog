#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The planned reviews of a real vault: planning, moving without touching memory, warnings and undo.

use std::fs;
use std::path::PathBuf;
use studyfrog_calendar::session::{Ends, EventKind, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_from_days};
use studyfrog_core::memory::{MemState, Sm2State};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::review_plan::{move_reviews, plan_reviews, undo_move};
use studyfrog_service::session::open_vault;
use studyfrog_service::timezone::{local_day_of, local_day_start};
use studyfrog_store::schedule::{
    StoredMem, StoredSm2, load_mem_state, save_mem_state, save_sm2_state,
};
use studyfrog_store::sessions::save_session;

mod a_move_changes_only_the_due_date_and_can_be_undone;
mod day;

use day::*;
