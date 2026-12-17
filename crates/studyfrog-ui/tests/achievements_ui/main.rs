#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The achievements screen and the moments that check them.

use studyfrog_ui::effect::EffectReports;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgReports;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model, running_model};
use common::{NOW_NS, sample_vault};
use egui_kittest::kittest::Queryable;
use studyfrog_core::achievement::Metric;
use studyfrog_core::run::RunMode;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_service::achievements::{AchievementReport, Entry};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{execute, worker_new};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{NoticeKind, Screen};

mod entry;
mod the_executor_measures_a_real_vault;
#[allow(unused_imports)]
use entry::*;
#[allow(unused_imports)]
use the_executor_measures_a_real_vault::*;
