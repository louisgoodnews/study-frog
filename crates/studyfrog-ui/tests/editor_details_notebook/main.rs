#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Integration tests for the details view tabbed notebook and stack due date editing.

use studyfrog_ui::effect::EffectPlanner;
use studyfrog_ui::msg::MsgEditor;
#[path = "../common/mod.rs"]
mod common;
use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::Date;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_core::uid::Uid;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::plan_msg::PlanMsg;
use studyfrog_ui::state::Screen;

mod note;
mod stack_notebook_tabs_and_inline_due_date_editing;
#[allow(unused_imports)]
use stack_notebook_tabs_and_inline_due_date_editing::*;

use note::*;
