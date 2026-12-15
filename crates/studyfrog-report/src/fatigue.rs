//! Within-session fatigue: recall and answer time by how long a run has been going and by the
//! position of the item in it, the point where they get worse, and a live check for a slow answer
//! (STORY-0103). Pure.

use studyfrog_core::review::Rating;

use crate::latency::percentile;
use crate::session_log::SessionSample;

mod buckets;
mod constants;
mod inflection;
mod report;
mod spike;
mod tally;
mod types;

use buckets::fill;
pub use buckets::pace_rate;
pub use constants::{
    LATENCY_RISE, MIN_PACE_REVIEWS, POSITION_EDGES, RECALL_DROP_POINTS, TIME_EDGES_MIN,
};
use inflection::{items_before, worse};
pub use report::fatigue_report;
pub use spike::latency_spike;
use tally::{add, minutes, percentiles};
pub use types::{FatigueReport, Inflection, PaceBucket};
