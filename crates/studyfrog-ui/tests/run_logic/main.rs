#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A rehearsal run: pure update logic, and the whole flow against a real vault and database.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::{run_to_idle, sample_vault};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating::{Again, Good};
use studyfrog_core::run::RunState;
use studyfrog_rehearsal::input::Action;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::run_update::{awaiting_rating, awaiting_reveal, is_over};
use studyfrog_ui::setup::{Preset, SetupEdit};
use studyfrog_ui::state::Screen;

mod count;
mod stray_keys_are_ignored_and_pausing_stops_the_clock;
#[allow(unused_imports)]
use stray_keys_are_ignored_and_pausing_stops_the_clock::*;

use count::*;
