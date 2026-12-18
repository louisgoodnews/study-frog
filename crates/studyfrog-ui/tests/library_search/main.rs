#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The search bar: Standard fields, the query box, errors, suggestions and the way between them.

use studyfrog_ui::msg::MsgBrowse;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, lib_item, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::status::Status;
use studyfrog_ui::library_search::{SearchMode, SearchMsg};
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;

mod model;
mod the_bar_is_on_screen_in_both_modes_and_named_for_assistive_technology;
#[allow(unused_imports)]
use the_bar_is_on_screen_in_both_modes_and_named_for_assistive_technology::*;

use model::*;
