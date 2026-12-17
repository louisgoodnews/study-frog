#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Marking items while rehearsing and the review after the run.

use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgRehearsal;
#[path = "../common/mod.rs"]
mod common;
use common::runs::{act, finished_run, mark_of};
use common::views::{assert_all_named, harness, running_model};
use common::{NOW_NS, sample_vault};
use egui_kittest::kittest::Queryable;
use studyfrog_core::event::{Difficulty, EventKind};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::review::review_rows;

mod marking_is_recorded_replaced_by_the_latest_mark_and_forgotten_for_the_next_item;
mod the_executor_refuses_to_change_a_review_that_does_not_exist;
#[allow(unused_imports)]
use marking_is_recorded_replaced_by_the_latest_mark_and_forgotten_for_the_next_item::*;
#[allow(unused_imports)]
use the_executor_refuses_to_change_a_review_that_does_not_exist::*;
