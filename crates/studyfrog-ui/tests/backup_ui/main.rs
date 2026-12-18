#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The backup section of the settings screen, and the worker doing a real backup and restore.

use studyfrog_ui::effect::EffectBackup;
use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, open_model};
use egui_kittest::kittest::Queryable;
use std::path::PathBuf;
use studyfrog_config::backup::Manifest;
use studyfrog_ui::backup_ui::{BackupMsg, Chosen};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod pick_file;
mod tall;
#[allow(unused_imports)]
use pick_file::*;

use tall::*;
