#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The home screen: its update logic and its view, headless.

use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_calendar::session::EventKind;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_service::home::{HomeSummary, StackDue, TodaySession, Upcoming};
use studyfrog_store::home::RunRow;
use studyfrog_store::overview::ItemRow;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::home_ui::HomeMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod day;
mod the_needs_attention_card_lists_the_items_with_their_reasons_and_opens_one;
#[allow(unused_imports)]
use the_needs_attention_card_lists_the_items_with_their_reasons_and_opens_one::*;

use day::*;
