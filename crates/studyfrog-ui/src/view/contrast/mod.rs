//! The contrastive drill window (STORY-0111): the prompts side by side with the shuffled answers to match,
//! then both full items side by side with the words that set each apart, and the distinction to keep.

use eframe::egui::{self, RichText};
use studyfrog_service::contrast::ContrastTarget;
use crate::contrast::{Contrast, ContrastMsg, msg, own_words, right};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

mod letters;
mod body;

pub(super) use letters::*;
pub use body::*;
