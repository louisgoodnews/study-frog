#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Roadmap tab: rows, bars, the axis, zoom, and 1000 rows inside the budget.

use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::msg::MsgBrowse;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, lib_item, open_model};
use egui_kittest::kittest::Queryable;
use std::time::Instant;
use studyfrog_core::status::Status;
use studyfrog_service::library_rows::LibraryItem;
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::stack_roadmap::{Zoom, axis, bar, px_per_day, rows, visible};
use studyfrog_ui::stack_view_ui::StackViewMsg;
use studyfrog_ui::state::Selection;

mod the_roadmap_stretches_over_the_room_there_is_instead_of_a_few_pixels;
mod today;
#[allow(unused_imports)]
use the_roadmap_stretches_over_the_room_there_is_instead_of_a_few_pixels::*;

use today::*;
