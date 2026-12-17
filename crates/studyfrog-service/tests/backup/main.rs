#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Backups and restores of a vault, its database and the settings.

use std::fs;
use std::path::Path;
#[path = "../backup_common/mod.rs"]
mod backup_common;
use backup_common::{make_vault, scratch};
use studyfrog_config::app::parse_app_settings;
use studyfrog_service::backup::{BackupOptions, create_backup};
use studyfrog_service::create::IdSource;
use studyfrog_service::kanban::board_or_default;
use studyfrog_service::restore::{read_manifest, restore_backup};
use studyfrog_service::session::open_vault;
use studyfrog_service::tar::{tar_bytes, tar_finish};

mod a_restore_refuses_a_folder_with_content_and_bad_archives_and_unsafe_paths;
mod opts;

use opts::*;
