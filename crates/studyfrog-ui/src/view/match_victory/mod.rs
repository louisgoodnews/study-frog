//! Calm mastery-first debrief summary for completed Match Mode rounds (Increment 1).
//!
//! Complies with Invariant P1 (no inherent impls) and `docs/specs/ui-calm.md`.

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::match_debrief::{MatchDebrief, mastery_nudge};
use studyfrog_rehearsal::match_mode::{compute_match_score, format_match_time};
use studyfrog_service::match_pairs::MatchFilter;
use crate::match_ui::debrief::{build_round_debrief, has_due_or_weak_in_pool, missed_drill_uids};
use crate::match_ui::{MatchMsg, MatchUiState};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::Palette;
use crate::view::{home_hero, kit};

mod draw;
mod draw_pair_confusions;

pub(super) use draw::*;
pub(super) use draw_pair_confusions::*;
