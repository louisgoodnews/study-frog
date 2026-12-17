//! The items of the selected stack (or the inbox), with a title filter and the new-card form.

use crate::msg::MsgBrowse;
use eframe::egui::{self, RichText};
use studyfrog_core::civil::format_date;
use crate::deadline_ui::deadline_of;
use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::state::{Selection, State};
use crate::theme::palette_of;
use crate::view::{gradient_panel, home_hero};

mod heading;
mod due_row;

pub use heading::*;
pub(super) use due_row::*;
