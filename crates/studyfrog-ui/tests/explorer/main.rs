#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The performance explorer on the reports screen.

use eframe::egui;
use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::effect::EffectReports;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_report::explore::{DayPoint, Perf};
use studyfrog_service::explore::{Explorer, Period, ReviewLine, Row, RowKind, Scope};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::explorer_ui::{ExplorerMsg, ReportTab};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

mod perf;
mod the_other_tab_still_shows_the_memory_reports;
#[allow(unused_imports)]
use the_other_tab_still_shows_the_memory_reports::*;

use perf::*;
