#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Familiarity in scheduling: a vault with one card, ratings at each due date, and what they left behind.

use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use studyfrog_calendar::session::{Ends, EventKind, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_from_days};
use studyfrog_core::event::{EventKind as RunEventKind, RunEvent};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunState;
use studyfrog_core::settings::{VaultSettings, vault_settings_default};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_core::views::{ViewEvent, ViewKind};
use studyfrog_rehearsal::input::StepOutput;
use studyfrog_service::rehearse::{RatingTiming, StepContext, record_step};
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{load_mem_state, load_sm2_state};
use studyfrog_store::sessions::save_session;
use studyfrog_store::views::insert_view;

mod chain;
mod day;

pub use chain::*;
pub use day::*;
