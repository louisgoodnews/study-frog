//! The end-of-run screen: the counts as tiles and bars, and a scrollable card for every item.
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_core::event::{Difficulty, difficulty_name};
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunState;
use studyfrog_slm::score::Verdict;

use crate::msg::Msg;
use crate::review::review_rows;
use crate::run_state::RunView;
use crate::state::State;
use crate::summary::summarize;
use crate::theme::palette_of;
use crate::view::{gradient_panel, kit, summary_items};

mod keys;
mod format_line;
mod names;
mod tab;
mod totals;

pub(crate) use self::keys::shortcuts;
pub(crate) use self::names::{mark_name, rating_name, rating_text, verdict_color, verdict_label};
pub use self::tab::draw;
use self::totals::counts;
