//! Rendering implementation for distractor multiple-choice exam view.

use eframe::egui::{self, CornerRadius, RichText, Stroke, Vec2};
use studyfrog_rehearsal::distractor::MultipleChoiceQuestion;
use crate::theme::{Palette, palette_of, tint};
use crate::view::exam_mcq::{McqState, mcq_select_choice, mcq_submit_or_next, new_mcq_state};
use crate::view::kit;

mod render_mcq_view;
mod render_actions;

pub use render_mcq_view::*;
pub(super) use render_actions::*;
