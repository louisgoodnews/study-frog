//! The job editor's form (STORY-0151): each job with its status and next run, its details (schedule, events, recent
//! runs), runs by hand, and the save. A run by hand is typed into the Console, so it is the same as `script run`.

use eframe::egui::{self, RichText};
use crate::console_ui::ConsoleMsg;
use crate::console_ui::jobs::{JobsEditor, JobsMsg};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::theme::palette_of;

mod send;
mod details;

pub use send::*;
pub(super) use details::*;
