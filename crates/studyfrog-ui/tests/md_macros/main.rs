#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0198: macros typed in the text turn into Markdown at the closing brace.

use studyfrog_ui::msg::MsgEditor;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::{Block, parse_blocks};
use studyfrog_ui::md_macros::{MACROS, expand_in, macro_before};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod expanded;
mod expanded_macro_library_works;
#[allow(unused_imports)]
use expanded::*;
#[allow(unused_imports)]
use expanded_macro_library_works::*;
