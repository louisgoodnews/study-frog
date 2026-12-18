#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The reviews the schedule planned, on the calendar: reading, dragging, moving by date, undo and the setting.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_calendar::review_plan::PlanEntry;
use studyfrog_core::civil::{date_new, date_to_days};
use studyfrog_core::memory::MemState;
use studyfrog_core::uid::Uid;
use studyfrog_service::review_plan::{Moved, Prior};
use studyfrog_store::due_dates::Dues;
use studyfrog_store::schedule::{StoredMem, load_mem_state, save_mem_state};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::planner::PlanMsg;
use studyfrog_ui::planner_reviews::{ReviewEffect, ReviewMsg};
use studyfrog_ui::state::{Screen, Selection};

mod an_entry_is_told_apart_opens_its_stack_and_offers_the_move_without_dragging;
mod review;

use review::*;
