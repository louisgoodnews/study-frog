#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Item status on screen: the menu on the item page, labels on list rows and a stack's roll-up.

use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, lib_item, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::status::Status;
use studyfrog_core::uid::Uid;
use studyfrog_md::status::status_of;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::edit_form::apply_form;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{EditAction, Msg};
use studyfrog_ui::state::{ItemRow, Selection};

mod a_failed_count_clears_the_roll_up_and_selecting_a_stack_asks_for_it;
mod card;
#[allow(unused_imports)]
use a_failed_count_clears_the_roll_up_and_selecting_a_stack_asks_for_it::*;
#[allow(unused_imports)]
use card::*;
