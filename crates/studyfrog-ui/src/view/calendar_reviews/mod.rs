//! The reviews the schedule planned, on the calendar: chips in the day cells that can be dragged to another day,
//! and the list under the chosen day with a date field, for those who do not drag.

use eframe::egui::{self, Align2, Pos2, Rect, Role, Sense, Stroke, WidgetInfo, vec2};
use studyfrog_calendar::review_plan::PlanEntry;
use studyfrog_core::civil::{Date, date_to_days};
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::planner_reviews::ReviewMsg;
use crate::state::State;
use crate::theme::{palette_of, tint};
use crate::view::{date_picker, home_hero};

mod dropped;
mod resolve;

pub use dropped::*;
pub use resolve::*;
