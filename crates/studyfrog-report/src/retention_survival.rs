//! True retention and empirical forgetting curves by stability tier (STORY-0107). Pure.
//!
//! The history is replayed through FSRS so every review knows the stability `S` and the interval `I`
//! the item had, and the time `t` since its previous review. Reviews are then counted by maturity
//! (`S >= 21` days), by timeliness (`t / I` early, on time, overdue) and, per stability tier, by the
//! relative elapsed time `t / S`, next to what FSRS predicted (`R(t, S)`).

use std::collections::HashMap;

use studyfrog_core::memory::MemState;
use studyfrog_core::review::Rating;
use studyfrog_srs::fsrs::{initial_state, interval_exact, next_state, retrievability};
use studyfrog_srs::params::Params;

pub use crate::survival_types::*;

mod constants;
mod counts;
mod fit;
mod report;
mod review;
mod tally;
mod tiers;

pub use constants::{MATURE_DAYS, MIN_FIT_REVIEWS, RATIO_EDGES, TIER_EDGES};
use counts::count;
use fit::rmse;
pub use fit::{fit_memory_scale, half_life_days};
pub use report::survival_report;
pub use review::SurvivalReview;
use tally::{add, edge_index};
use tiers::empty_tiers;
