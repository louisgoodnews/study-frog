#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Typed answers are compared with the reference and the result guides, never forces, the rating.

use common::views::{harness, running_model};
use common::{NOW_NS, sample_vault};
use egui_kittest::kittest::Queryable;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_service::compare::Scored;
use studyfrog_slm::score::{Score, Verdict};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectRehearsal;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;

mod scored;
mod the_executor_scores_against_a_real_card_offline;
