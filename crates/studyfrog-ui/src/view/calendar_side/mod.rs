//! The calendar's side panel (EPIC-073, STORY-0228): the chosen day's sessions, the planned reviews, what is coming up
//! and the entry button. The entries are cards in the redesign style; the actions are the same as before.

use eframe::egui::{self, RichText};
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::{EventKind, Occurrence, Repeat, Session, event_kind_name};
use studyfrog_core::civil::{add_days, format_date, format_minute};
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::{home_hero, kit};

mod upcoming_days;
mod occurrence_row;

pub(super) use upcoming_days::*;
pub(super) use occurrence_row::*;
