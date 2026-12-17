#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Helpers for the headless view tests.

use egui_kittest::Harness;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::vault_settings_default;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::{Problem, StackRow, VaultOverview};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply, frame};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
use studyfrog_ui::state::VaultInfo;

mod app;
mod lib_item;

pub use app::*;
#[allow(unused_imports)]
pub use lib_item::*;
