//! Replaying a review history to tell whether familiarity improves FSRS's predictions of recall
//! (`docs/research/familiarity-and-fsrs.md`, section 7). Pure: the caller supplies each item's events.
//!
//! At every review after an item's first, the plain prediction is FSRS's retrievability `R(t, S)`; the adjusted one is
//! `R(t, S * m)` with the factor `m` of the item's familiarity just before the review. Both are scored against whether
//! the user recalled (any rating but Again) by log loss and a table of calibration bins.

use studyfrog_core::memory::MemState;
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_srs::familiarity::{FactorParams, factor_params_default, familiarity_factor};
use studyfrog_srs::fsrs::{initial_state, next_state, retrievability};
use studyfrog_srs::params::Params;

use crate::familiarity::{FamContext, FamEvent, familiarity};
use crate::familiarity_types::fam_params_default;

mod calibration;
mod constants;
mod fit;
mod records;
mod run;
mod types;

use calibration::calibration;
pub use constants::MIN_REVIEWS;
use constants::{BINS, DAY_MS, HALVES, MARGIN, STRENGTHS, TRAIN_SHARE};
use fit::{adjusted, factor, fit, loss};
use records::{Record, records};
pub use run::replay;
pub use types::{Bin, ReplayItem, ReplayReport, Verdict};
