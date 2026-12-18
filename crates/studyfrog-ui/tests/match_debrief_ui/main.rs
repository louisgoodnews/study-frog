#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless and `egui_kittest` tests for Match Mode debrief, anti-farming nudge, and drill launch.

#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use std::fs;
use std::path::{Path, PathBuf};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_rehearsal::match_mode::{TileKind, match_session_new};
use studyfrog_service::match_pairs::MatchFilter;
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::match_ui::MatchMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

mod dir;
mod vault_match_defaults_due_first_renders_debrief_and_launches_practice_drill;
#[allow(unused_imports)]
use vault_match_defaults_due_first_renders_debrief_and_launches_practice_drill::*;

use dir::*;
