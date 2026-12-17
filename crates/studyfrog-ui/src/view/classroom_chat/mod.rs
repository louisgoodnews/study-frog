//! The lecture chat (TASK-0293): role-badged turns from the teacher, simulated students and the user,
//! the lecture controls, and the composer for questions and comments.

use eframe::egui::{self, Button, Color32, Key, RichText, TextEdit};
use studyfrog_core::classroom::{ChatTurn, ClassroomSession, Participant};
use studyfrog_core::classroom_ops::participant_name;
use crate::classroom_types::ClassroomMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::{Palette, palette_of, tint};

mod send;
mod controls;

pub use send::*;
pub(super) use controls::*;
