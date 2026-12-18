//! Timetable schedule planner for lectures and lessons (STORY-0141).

mod form;
use self::form::draw_form;
use eframe::egui::{self, RichText};
use studyfrog_calendar::timetable::{DAY_NAMES, TimetableEntry, lesson_label, lessons_on_weekday};
use studyfrog_core::civil::format_minute;
use studyfrog_core::uid::Uid;
use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::timetable_form::TimetableForm;
use crate::view::{home_hero, kit};

mod weekday_name;
mod draw_entry_card;

pub use weekday_name::*;
pub(super) use draw_entry_card::*;
