#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Integration tests for calendar views and timetable updates.

use studyfrog_ui::effect::EffectPlanner;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::run_to_idle;
use studyfrog_calendar::timetable::TimetableEntry;
use studyfrog_core::civil::Date;
use studyfrog_core::uid::Uid;
use studyfrog_service::timetable::save_timetable_entry_checked;
use studyfrog_ui::calendar_mode::CalendarViewMode;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::model::Model;
use studyfrog_ui::plan_msg::PlanMsg;
use studyfrog_ui::state::{Screen, State};
use studyfrog_ui::update::update;

mod calendar_view_mode_switches;
mod stored_lectures_are_listed_after_a_restart;

use calendar_view_mode_switches::*;
