//! Entry editor form with ratings, links, minutes, and Markdown reflections.

use super::editor_ratings::ratings_section;
use crate::diary_msg::DiaryMsg;
use crate::diary_types::DiaryEditDraft;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::State;
use eframe::egui::{self, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;

mod bottom_actions;
mod diary_msg;

pub(super) use bottom_actions::*;
pub use diary_msg::*;
