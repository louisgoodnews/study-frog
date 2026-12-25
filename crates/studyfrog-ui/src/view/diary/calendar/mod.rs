//! Month calendar view of diary entries.

use crate::diary_filter::entries_for_date;
use crate::diary_msg::DiaryMsg;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{home_hero, redesign_parts};
use eframe::egui::{self, RichText, Role, WidgetInfo, vec2};
use studyfrog_core::civil::{Date, Weekday, format_date, month_grid};

mod day_entries_pane;
mod month_names;

pub(super) use day_entries_pane::*;
pub use month_names::*;
