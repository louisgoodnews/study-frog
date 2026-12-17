#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The editor's real widgets, headless.

use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::state::Screen;
#[path = "../common/mod.rs"]
mod common;

mod editing;
mod undo_and_redo_work_in_the_text_areas;
#[allow(unused_imports)]
use undo_and_redo_work_in_the_text_areas::*;

use editing::*;
