#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! User profiles: the menu, the update logic and the worker with real files.

use studyfrog_ui::effect::EffectBackup;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_config::profiles::Profiles;
use studyfrog_core::settings::AppSettings;
use studyfrog_ui::chrome::{ChromeMsg, Menu};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::profile_ui::ProfileMsg;
use studyfrog_ui::state::Screen;

mod the_worker_starts_with_the_profile_in_use_and_gives_a_new_one_its_own_folder;
mod two;
#[allow(unused_imports)]
use the_worker_starts_with_the_profile_in_use_and_gives_a_new_one_its_own_folder::*;
#[allow(unused_imports)]
use two::*;
