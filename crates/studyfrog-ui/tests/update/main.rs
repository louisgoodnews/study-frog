#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The pure update function: every transition, no I/O.

use studyfrog_core::settings::{AppSettings, vault_settings_default};
use studyfrog_store::overview::VaultOverview;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgVault;
use studyfrog_ui::state::{NoticeKind, Screen, State, VaultInfo};
use studyfrog_ui::update::update;

mod info;
mod navigation_needs_an_open_vault_and_closing_resets;
#[allow(unused_imports)]
use navigation_needs_an_open_vault_and_closing_resets::*;

use info::*;
