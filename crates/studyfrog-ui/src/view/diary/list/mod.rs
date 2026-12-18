//! List view of diary entries with stack and rating filters.

use crate::msg::MsgBrowse;
use eframe::egui::{self, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_core::civil::format_date;
use studyfrog_core::diary::STANDARD_SCALES;
use crate::diary_filter::filter_entries;
use crate::diary_msg::DiaryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{home_hero, redesign_parts};

mod diary_msg;
mod filter_controls;

pub use diary_msg::*;
pub(super) use filter_controls::*;
