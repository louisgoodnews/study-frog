#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The home summary from a real vault's history.

use std::fs;
use std::path::PathBuf;
use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, utc_to_local};
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::day::day_from;
use studyfrog_service::home::home_summary;
use studyfrog_service::planning::save_session_checked;
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

mod dir;
mod due_items_come_most_overdue_first_and_the_next_week_lists_other_days_only;

use dir::*;
