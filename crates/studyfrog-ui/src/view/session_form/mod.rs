//! The session form of the calendar.

use eframe::egui::{self, ComboBox};
use studyfrog_calendar::session::{EVENT_KINDS, event_kind_name};
use studyfrog_core::uid::Uid;

use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::session_form::{EndsKind, FormEdit, REMINDER_CHOICES, RepeatKind, SessionForm};
use crate::state::State;
use crate::view::date_picker::{date_field, today_of};
use crate::view::widgets::text_field;

mod fields;
mod repeat;
mod rows;
mod tab;

use self::fields::{edit, field};
use self::repeat::repeat_rows;
use self::rows::{kind_row, reminder_row, stack_picker};
pub use self::tab::draw;
