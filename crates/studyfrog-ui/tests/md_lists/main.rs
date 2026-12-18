#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Enter and Backspace in lists: the pure edits, the real editor, and the preview's list markers.

use studyfrog_ui::msg::MsgEditor;
#[path = "../common/mod.rs"]
mod common;
use common::views::{harness, open_model};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_core::uid::Uid;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::md_lists::{on_backspace, on_enter};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;

mod end;
mod list_markers_in_the_preview_are_level_with_their_text;
#[allow(unused_imports)]
use end::*;
#[allow(unused_imports)]
use list_markers_in_the_preview_are_level_with_their_text::*;
