#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI and update tests for marking folders as stacks or normal folders (TASK-0217).

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use common::{NOW_NS, sample_vault};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::Snapshot;
use studyfrog_service::stack_mark_plan::UnmarkPlan;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::modal::{Modal, ModalMsg, ToastAction};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::stack_mark_ui::StackMarkEffect;
use studyfrog_ui::state::Selection;

mod executor_runs_mark_and_unmark_against_real_vault;
mod sample_plan;
