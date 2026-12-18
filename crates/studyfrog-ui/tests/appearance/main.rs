#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Appearance and start-up settings in the state: stored and saved at once, apart per setting.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use studyfrog_core::appearance::{
    Accent, Appearance, Density, StartScreen, ThemeChoice, WindowState,
};
use studyfrog_ui::appearance_ui::{AppearanceMsg, start_screen, wants_window};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod set;
mod the_start_screen_follows_the_setting_and_the_last_screen_is_remembered;
#[allow(unused_imports)]
use the_start_screen_follows_the_setting_and_the_last_screen_is_remembered::*;

use set::*;
