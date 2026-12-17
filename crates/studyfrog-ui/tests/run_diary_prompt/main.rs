#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for TASK-0173: Post-rehearsal diary prompt on the run summary screen.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::sample_vault;
use common::views::{harness, running_model};
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use studyfrog_core::diary::RatingValue;
use studyfrog_core::run::{RunMode, RunState};
use studyfrog_md::ulid::format_ulid;
use studyfrog_ui::diary_types::DiaryEffect;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};

mod finish_run;
mod submitting_creates_diary_entry_linking_run_and_items;
#[allow(unused_imports)]
use submitting_creates_diary_entry_linking_run_and_items::*;

use finish_run::*;
