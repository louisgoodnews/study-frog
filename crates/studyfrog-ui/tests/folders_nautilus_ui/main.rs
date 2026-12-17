#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI and logic tests for the Nautilus/Thunar-style Folders redesign (EPIC-074).

#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::folders_browse::{BrowseMsg, FoldersViewMode, SortColumn, visible_dir_entries};
use studyfrog_ui::folders_types::{EntryKind, FolderEntry, FoldersMsg, SortOrder};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

mod directory_navigation_breadcrumbs_and_selection_status_pill;
mod entry;

use entry::*;
