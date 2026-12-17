#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The rehearsal screen's real widgets, headless: clicks, keys, pause, summary, accessibility.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model, running_model};
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use studyfrog_core::event::EventKind;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{RunMode, RunState};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::SetupStep;
use studyfrog_ui::state::Screen;

mod session_state;
mod typing_an_answer_does_not_trigger_shortcuts_and_submitting_reveals_the_reference;
#[allow(unused_imports)]
use typing_an_answer_does_not_trigger_shortcuts_and_submitting_reveals_the_reference::*;

use session_state::*;
