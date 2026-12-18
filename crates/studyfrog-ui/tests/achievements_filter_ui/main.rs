#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The achievements filter, their grouping, and the summary on a stack's page.

use studyfrog_ui::effect::EffectReports;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgReports;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::achievement::Metric;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::achievements::{AchievementReport, Entry};
use studyfrog_ui::achievements::{
    AchievementsMsg, Filter, groups, stack_counts, stacks_of, visible,
};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{Screen, Selection};

mod entry;
mod the_report_is_asked_for_once_when_a_stack_page_needs_it;
mod the_tabs_explain_what_they_show;
#[allow(unused_imports)]
use entry::*;
#[allow(unused_imports)]
use the_report_is_asked_for_once_when_a_stack_page_needs_it::*;
#[allow(unused_imports)]
use the_tabs_explain_what_they_show::*;
