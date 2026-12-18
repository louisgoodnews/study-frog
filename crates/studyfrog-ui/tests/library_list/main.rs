#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The library list's logic: loading, the stack and the search, sorting and the columns.

use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{lib_item, open_model};
use studyfrog_core::query::{Field, Order};
use studyfrog_core::status::Status;
use studyfrog_service::library_rows::LibraryItem;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::library_ui::{
    COLUMNS, Column, DEFAULT_COLUMNS, LibraryMsg, cell, columns_from_text, columns_to_text,
};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};

mod item;
mod sorting_by_several_columns_keeps_at_most_three_keys_and_ignores_unsortable_ones;
#[allow(unused_imports)]
use sorting_by_several_columns_keeps_at_most_three_keys_and_ignores_unsortable_ones::*;

use item::*;
