#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0096 through the real worker: assigning keys after a confirmation, finding items by key in
//! the library and in the top bar, the key column and the key badge, and undoing the assignment.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_ui::chrome::ChromeMsg;
use studyfrog_ui::item_look::{keyless_count, stack_by_key};
use studyfrog_ui::library_bulk::{BulkMsg, LibraryEffect};
use studyfrog_ui::library_ui::{Column, DEFAULT_COLUMNS, LibraryMsg, cell};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod bulk;
mod the_library_offers_assign_keys_and_asks_first;
#[allow(unused_imports)]
use the_library_offers_assign_keys_and_asks_first::*;

use bulk::*;
