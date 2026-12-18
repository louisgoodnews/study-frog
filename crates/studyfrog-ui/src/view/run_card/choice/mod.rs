//! The options of a choice item on the rehearsal card (STORY-0222): radio buttons or checkboxes
//! before the answer, the marked options after it, and the keys that pick them.

use super::*;
use eframe::egui::{CornerRadius, Stroke};
use studyfrog_core::uid::Uid;
use studyfrog_md::choice::{ChoiceBlock, is_multiple};
use crate::msg::MsgRehearsal;
use crate::run_state::choice::{can_submit, picked_for};
use crate::run_update::choice::{ChoiceMsg, pending_block};

mod prompt_or;
mod answering;

pub(crate) use prompt_or::*;
pub(super) use answering::*;
