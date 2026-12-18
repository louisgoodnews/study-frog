#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0238 and TASK-0240: Exam in the setup, a whole exam through the real worker, and the Runs report.

use studyfrog_ui::effect::EffectReports;
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::run_to_idle;
use common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use studyfrog_core::exam::ExamGrade;
use studyfrog_core::plan::{ItemKind, ScheduleEffect};
use studyfrog_core::run::RunMode;
use studyfrog_rehearsal::input::Action;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::explorer_ui::ReportTab;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::{Preset, SetupEdit, SetupForm, SetupStep, apply_edit, plan_from_form};
use studyfrog_ui::state::Screen;

mod the_setup_offers_exam_with_its_rules_and_an_exam_plan_never_schedules;
#[allow(unused_imports)]
use the_setup_offers_exam_with_its_rules_and_an_exam_plan_never_schedules::*;
