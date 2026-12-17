#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The reading-speed test and its use as the baseline of the review.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::reading::word_count;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::reading_test::{ReadingTestMsg, TEXT, TestPhase};
use studyfrog_ui::state::Screen;

mod test;
mod the_answer_comparison_choice_is_kept_and_the_thresholds_are_explained;
#[allow(unused_imports)]
use test::*;
#[allow(unused_imports)]
use the_answer_comparison_choice_is_kept_and_the_thresholds_are_explained::*;
