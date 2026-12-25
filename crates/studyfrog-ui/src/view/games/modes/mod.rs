//! Survival, Sequence, and Quiz Grid game views (`EPIC-079`).

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;
use eframe::egui::{self, RichText};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::sequence::{SequenceSession, sequence_debrief};
use studyfrog_rehearsal::survival::{
    SurvivalOutcome, SurvivalSession, current_survival_item, survival_debrief,
};

mod draw_sequence;
mod send;

pub(super) use draw_sequence::*;
pub(super) use send::*;
