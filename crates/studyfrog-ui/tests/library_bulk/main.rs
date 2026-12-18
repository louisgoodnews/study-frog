#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Selecting rows, bulk edits through the real worker, undo, and saved filters.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{assert_all_named, harness, lib_item, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::status::Status;
use studyfrog_service::bulk::BulkEdit;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::library_bulk::{BulkMsg, LibraryEffect};
use studyfrog_ui::library_search::{SearchMode, SearchMsg};
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod bulk;
mod saved_filters_are_saved_listed_reopened_and_removed;
#[allow(unused_imports)]
use saved_filters_are_saved_listed_reopened_and_removed::*;

use bulk::*;
