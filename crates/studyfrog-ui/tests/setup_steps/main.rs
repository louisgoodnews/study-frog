#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The run setup as three steps: what, how, review.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::{Order, ScheduleEffect};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::{Preset, SetupEdit, SetupStep};
use studyfrog_ui::state::Screen;

mod setup_model;
mod the_how_step_offers_least_familiar_first_and_a_familiarity_filter_that_reaches_the_plan;

use setup_model::*;
