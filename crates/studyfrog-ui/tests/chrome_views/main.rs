#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The top bar, sidebar and menus, drawn headless.

use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::chrome::{ChromeMsg, Menu, unread};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::modal::Modal;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;
#[path = "../common/mod.rs"]
mod common;

mod bar;
mod the_vault_switcher_offers_the_other_recent_vaults;
#[allow(unused_imports)]
use bar::*;
#[allow(unused_imports)]
use the_vault_switcher_offers_the_other_recent_vaults::*;
