//! Bio check-in prompt (`STORY-0253`) and Reports > Bio view (`EPIC-078`).

use eframe::egui::{self, RichText};
use studyfrog_core::bio::{BioKind, BioPromptTiming, bio_kind_label};
use studyfrog_report::bio::should_prompt_kind;
use studyfrog_service::bio::bio_uid_string;
use crate::msg::Msg;
use crate::setup::bio::BioMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

mod send;
mod draw_bio_report;

pub use send::*;
pub use draw_bio_report::*;
