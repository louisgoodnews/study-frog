#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless acceptance tests for TASK-0213: References in the interface.

use studyfrog_ui::effect::EffectImport;
use studyfrog_ui::msg::MsgEditor;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model, stack};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::bulk::BulkEdit;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::library_bulk::{BulkMsg, LibraryEffect};
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::modal::ModalMsg;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::{EditAction, Msg};

mod card_with_refs;
mod stack_backlog_includes_items_that_are_referenced;
