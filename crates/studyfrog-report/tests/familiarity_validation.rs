#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Validation of familiarity on the simulated history: before a review, does the value tell the reviews that
//! were recalled from the ones that were forgotten? The result is recorded in docs/specs/reports.md.

use std::collections::HashMap;

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_report::familiarity::{FamContext, FamEvent, fam_params_default, familiarity};
use studyfrog_report::simulate::{SimConfig, simulate_history};
use studyfrog_srs::params::params_default;

#[path = "familiarity_validation/constants.rs"]
mod constants;
#[path = "familiarity_validation/due_date.rs"]
mod due_date;
#[path = "familiarity_validation/gap.rs"]
mod gap;
#[path = "familiarity_validation/points.rs"]
mod points;
#[path = "familiarity_validation/rank.rs"]
mod rank;
#[path = "familiarity_validation/recall.rs"]
mod recall;
#[path = "familiarity_validation/truth.rs"]
mod truth;

use constants::DAY;
use points::points_for;
use rank::{auc, spearman};
use truth::learner;
