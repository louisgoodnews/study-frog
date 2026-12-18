//! Helper operations for the planner state (STORY-0141, STORY-0142).

use crate::effect::EffectPlanner;
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::Session;
use studyfrog_core::civil::{Date, add_days, add_months};
use crate::calendar_mode::CalendarViewMode;
use crate::effect::Effect;
use crate::planner::{Planner, grid_of};
use crate::session_form::session_from_form;
use crate::state::{Notice, NoticeKind, State};
use crate::timetable_form::timetable_from_form;

mod failed;
mod save_timetable;

pub use failed::*;
pub use save_timetable::*;
