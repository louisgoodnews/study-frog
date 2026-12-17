#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure
//! Empirical persistence test for Milestone 3: Stack Due Date through real Worker & SQLite vault.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::run_to_idle;
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::Date;
use studyfrog_core::uid::Uid;
use studyfrog_ui::deadline_ui::deadline_of;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::model::Model;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::plan_msg::PlanMsg;
use studyfrog_ui::state::Screen;

mod test_stack_due_date_real_vault_persistence_lifecycle;
