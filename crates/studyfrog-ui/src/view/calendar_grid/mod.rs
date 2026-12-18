//! The month grid of the calendar: a header, six weeks of day cells with the entries as coloured chips.

use eframe::egui::{self, Align2, Color32, Rect, RichText, Role, Sense, Stroke, WidgetInfo, vec2};
use studyfrog_calendar::session::{EventKind, Occurrence, Session};
use studyfrog_core::civil::{Date, format_date};
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::planner::{PlanMsg, grid_of};
use crate::state::State;
use crate::theme::{Palette, palette_of, tint};
use crate::view::calendar_reviews;
use crate::view::homework_marks;

mod months;
mod day_cell;

pub use months::*;
pub(super) use day_cell::*;
