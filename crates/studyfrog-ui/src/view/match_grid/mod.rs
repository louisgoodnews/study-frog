//! Match mode in the redesign style (EPIC-073, EPIC-075): the gradient headline, scope/filter controls,
//! HUD row, and responsive centered tile grid backed by real vault flashcards and questions.
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic in free functions.

use eframe::egui::{self, Color32, CornerRadius, RichText, Role, Sense, Stroke, Vec2, WidgetInfo};
use studyfrog_rehearsal::match_mode::{MatchModeSession, MatchTile, TileKind, TileStatus};
use crate::match_ui::MatchMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::style::{CARD_RADIUS, Style, style_of};
use crate::theme::{Palette, palette_of};
use crate::view::{gradient_panel, match_controls, match_victory};

mod header_height;
mod draw_tile_grid;

pub(super) use header_height::*;
pub use draw_tile_grid::*;
