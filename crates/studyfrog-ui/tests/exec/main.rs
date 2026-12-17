#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The executor and update together, against a real vault and a real config directory.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::{run_to_idle, sample_vault, temp_dir};
use std::fs;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{NoticeKind, Screen};

mod startup_reopens_the_remembered_vault_and_lands_on_home;
mod ticks_pick_up_new_files_and_settings_changes_without_reopening;
