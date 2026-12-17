//! Calendar 7-day weekly schedule view (STORY-0142).

use eframe::egui::{self, RichText, Role, Sense, WidgetInfo, vec2};
use crate::view::homework_marks;
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::{Occurrence, Session, event_kind_name};
use studyfrog_core::civil::{Date, add_days, format_date, format_minute, weekday, weekday_index};
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::{home_hero, kit};

mod start_hour;
mod draw_hour_row;

pub use start_hour::*;
pub(super) use draw_hour_row::*;
