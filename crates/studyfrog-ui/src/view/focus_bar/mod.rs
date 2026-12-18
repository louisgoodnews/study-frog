//! The focus timer in the top bar (STORY-0112): a quiet "Focus" button while idle, the phase and time left
//! while it runs; its menu starts, pauses, resets, skips the break and picks the preset and the stack. A card
//! offers the break and a diary entry when a work block ends.

use eframe::egui::{self, RichText};
use crate::focus_timer::{self as ft, PRESETS, Phase, Preset};
use crate::focus_ui::{FocusMsg, msg};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

mod label;
mod stack_choice;

pub use label::*;
pub use stack_choice::*;
