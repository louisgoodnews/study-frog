#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Appearance settings shown at once on the running application, from the keyboard and from the Settings tab.

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use studyfrog_core::appearance::{Accent, Density, StartScreen, ThemeChoice};
use studyfrog_ui::appearance_ui::AppearanceMsg;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod style_of;
mod the_profile_menu_switches_the_theme_too;
