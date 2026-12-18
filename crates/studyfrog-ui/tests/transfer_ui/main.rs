#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The import and export dialog: entry points, the export mode question, the preview, duplicates, a cancel, and the files written.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::xfer_zip::read_zip;
use studyfrog_store::schedule::insert_review;
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::modal::{Modal, ModalMsg};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};
use studyfrog_ui::transfer_ui::{Format, Tab, TransferMsg};

mod an_export_asks_for_the_mode_and_only_the_advanced_mode_writes_the_review_history;
mod t;

use t::*;
