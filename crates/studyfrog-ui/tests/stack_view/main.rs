#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The page of a stack: header, tabs remembered per stack, the Summary read when its tab opens.

use common::flow::{opened, send};
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::status::Status;
use studyfrog_core::uid::Uid;
use studyfrog_service::stack_summary::{Activity, Happened, StackSummary, SubStack};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::library_bulk::LibraryEffect;
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
use studyfrog_ui::stack_view_ui::{StackTab, StackViewMsg, tab_of};
use studyfrog_ui::state::{Screen, Selection};
#[path = "../common/mod.rs"]
mod common;

mod stack;
mod the_actions_do_what_they_say;
#[allow(unused_imports)]
use the_actions_do_what_they_say::*;

use stack::*;
