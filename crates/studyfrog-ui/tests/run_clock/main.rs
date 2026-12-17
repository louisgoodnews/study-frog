#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Pacing in the run setup and the clock on the rehearsal screen: presets, warnings, the end of a countdown, count up.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_service::content::ItemContent;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::run_clock::{Warning, clock_of, mmss};
use studyfrog_ui::setup::{SetupEdit, SetupStep};
use studyfrog_ui::setup_form::plan_from_form;
use studyfrog_ui::setup_pacing::{PacingEdit, PacingKind};
use studyfrog_ui::state::Screen;

mod a_countdown_shows_the_time_left_warns_in_text_and_ends_by_itself_without_rating_the_item_on_screen;
mod pacing;

use pacing::*;
