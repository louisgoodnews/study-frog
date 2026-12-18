#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The memory game's entry points: from a calendar session and a planned review (BUG-0046), and
//! from a stack page while a rehearsal run is open (BUG-0047).

use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{harness, open_model, running_model};
use egui_kittest::kittest::Queryable;
use studyfrog_calendar::review_plan::PlanEntry;
use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_new, date_to_days};
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::planner::PlanMsg;
use studyfrog_ui::planner_reviews::ReviewMsg;
use studyfrog_ui::setup::memory::{MemoryMsg, MemoryUi};
use studyfrog_ui::state::{Screen, Selection};

mod session;
#[allow(unused_imports)]
use session::*;
