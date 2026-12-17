#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI and interaction tests for the Folders file explorer view (TASK-0204).

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::folders_browse::FoldersViewMode;
use studyfrog_ui::folders_types::{EntryKind, FolderEntry, FoldersKey, FoldersMsg, SortOrder};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod entry;
mod folders_toolbar_expand_collapse_and_sort;
#[allow(unused_imports)]
use folders_toolbar_expand_collapse_and_sort::*;

use entry::*;
