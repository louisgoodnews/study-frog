//! The math drill view (STORY-0184): the problem, its given values as badges, the working rows with
//! a keypad, the check with its feedback, and the full solution on demand.

use eframe::egui::{self, Frame, Stroke, TextEdit};
use studyfrog_rehearsal::formula_report::score_report;
use studyfrog_rehearsal::formula_trace::{TraceStep, Verdict, se_trace, verdict};
use crate::msg::Msg;
use crate::setup::math::{MathDrill, MathMsg, STEP_LABELS};
use crate::theme::palette_of;
use crate::view::kit;

mod keys;
mod keypad;

pub use keys::*;
pub(super) use keypad::*;
