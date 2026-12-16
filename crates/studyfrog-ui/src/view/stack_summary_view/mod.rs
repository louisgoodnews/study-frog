//! The Summary tab of a stack: four cards, the status ring, priorities, types, the activity feed and the sub-stacks.
//! Every chart carries its numbers as text, so nothing depends on seeing a colour.
use crate::msg::MsgBrowse;

use std::f32::consts::TAU;

use eframe::egui::{self, Stroke, vec2};
use studyfrog_core::priority::{PRIORITIES, priority_name};
use studyfrog_core::status::{STATUSES, status_label};
use studyfrog_service::stack_summary::{Activity, Happened, StackSummary, SubStack, WINDOW_DAYS};

use crate::msg::Msg;
use crate::state::{Selection, State};
use crate::theme::palette_of;
use crate::view::kit;

mod figures;
mod lists;
mod ring;
mod tab;

use self::figures::{cards, priorities, types};
use self::lists::{feed, substack};
use self::ring::ring;
pub use self::tab::draw;
