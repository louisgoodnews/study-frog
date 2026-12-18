#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The calendar and the board through update and the real executor, against a real vault.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::run_to_idle;
use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::Model;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::planner::PlanMsg;
use studyfrog_ui::session_form::{EndsKind, FormEdit, RepeatKind};
use studyfrog_ui::state::Screen;

mod plan;
mod starting_a_rehearsal_from_a_session_filters_to_its_stack;
#[allow(unused_imports)]
use starting_a_rehearsal_from_a_session_filters_to_its_stack::*;

use plan::*;
