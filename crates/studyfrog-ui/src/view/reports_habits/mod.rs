//! The Habits tab of the reports: recall and answer time by local hour and weekday with the peak and trough
//! (STORY-0102), and how recall and pace change within a run (STORY-0103). Every bar carries its numbers as text.

use eframe::egui;
use studyfrog_report::chronotype::{
    ChronotypeReport, ClockBucket, ClockWindow, MIN_BUCKET_REVIEWS, with_windows,
};
use studyfrog_report::fatigue::{FatigueReport, PaceBucket, pace_rate};

use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::report_rows::{DetailRow, detail_rows};

mod clock;
mod fatigue;
mod tab;
mod text;

pub use self::clock::THRESHOLDS;
use self::clock::clock;
use self::fatigue::fatigue;
pub use self::tab::draw;
use self::text::{pace_text, percent, range, rate, seconds, window_text};
