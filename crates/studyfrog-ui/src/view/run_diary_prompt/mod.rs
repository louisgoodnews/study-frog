//! Post-rehearsal diary prompt view component. Pure: no I/O, emits messages.
//! See Section 5 of `docs/specs/diary.md`.

use eframe::egui::{self, Key, RichText, Role, WidgetInfo};
use studyfrog_core::civil::format_date;
use studyfrog_core::diary::{RatingValue, rating_standard_score};
use studyfrog_md::ulid::format_ulid;

use crate::diary_msg::DiaryMsg;
use crate::diary_scales::{scale_level_label, scale_level_tooltip, standard_scale_info};
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

mod actions;
mod scales;
mod tab;

use self::actions::{draw_actions, draw_reflection_input};
use self::scales::draw_scales;
pub use self::tab::draw;
