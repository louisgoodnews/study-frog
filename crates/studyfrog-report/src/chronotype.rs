//! When the learner remembers best: recall, volume and answer time by local hour of the day and by
//! weekday, with the peak and trough windows (STORY-0102). Pure.
//!
//! Every review and every answer time carries its own UTC offset, so a history that spans a clock
//! change or a journey is placed in the local hour it happened in.

use studyfrog_core::review::Rating;

use crate::latency::percentile;

mod buckets;
mod clock;
mod constants;
mod profile;
mod types;
mod windows;

use buckets::{add_review, finish, rate, score};
pub use clock::{local_hour, local_weekday};
pub use constants::{MIN_BUCKET_REVIEWS, WINDOW_HOURS};
use constants::{MS_PER_DAY, MS_PER_HOUR};
pub use profile::{chronotype, with_windows};
pub use types::{ChronotypeReport, ClockBucket, ClockWindow, TimedLatency, TimedReview};
use windows::{overlaps, window};
