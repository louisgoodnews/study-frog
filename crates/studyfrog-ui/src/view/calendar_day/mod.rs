//! Single-day hourly agenda view with review workload (STORY-0142).

use eframe::egui::{self, RichText, vec2};
use studyfrog_calendar::session::{EventKind, Occurrence, Repeat, Session, event_kind_name};
use studyfrog_core::civil::{format_date, format_minute};
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::homework_marks;
use crate::view::{home_hero, kit};

mod start_hour;
mod draw_day_card;

pub use start_hour::*;
pub(super) use draw_day_card::*;
