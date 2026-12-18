#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The real egui views, run headlessly with the kittest harness: clicks, typing, navigation.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{App, harness, open_model};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::settings::AppSettings;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{NoticeKind, Screen};

mod notices_show_in_the_status_bar_and_can_be_dismissed;
mod the_vault_dialog_opens_a_typed_path_and_the_welcome_page_lists_recent_vaults;
#[allow(unused_imports)]
use notices_show_in_the_status_bar_and_can_be_dismissed::*;
#[allow(unused_imports)]
use the_vault_dialog_opens_a_typed_path_and_the_welcome_page_lists_recent_vaults::*;
