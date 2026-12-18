#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0115: the spacing rhythm obeys the rule of halves at every density (tokens, egui's style and the drawn
//! Settings page), controls are drawn by fill without outlines unless high contrast is on, and every screen shows at
//! most one accent-filled primary action.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{harness, open_model, running_model};
use eframe::egui;
use egui_kittest::kittest::Queryable;
use studyfrog_core::appearance::{Appearance, Density};
use studyfrog_core::run::RunMode;
use studyfrog_ui::app_settings_ui::{SettingsTab, SettingsTabMsg};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};
use studyfrog_ui::theme::{Look, palette_with};
use studyfrog_ui::theme_apply::apply_look;
use studyfrog_ui::theme_space::{primaries, rhythm};

mod densities;
mod every_screen_has_at_most_one_accent_filled_primary_action;
#[allow(unused_imports)]
use every_screen_has_at_most_one_accent_filled_primary_action::*;

use densities::*;
