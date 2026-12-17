//! FSRS parameter evaluation metrics and optimization runner.
//!
//! Evaluates calibration quality (RMSE, log-loss) and fits personal FSRS-6 weights
//! directly from historical review logs in SQLite.

use crate::schedule::{calibrated_initial, timing_difficulty};
use rusqlite::Connection;
use std::collections::HashMap;
use studyfrog_core::memory::MemState;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::uid::Uid;
use studyfrog_srs::fsrs::next_state;
use studyfrog_srs::optimizer::{
    AdamConfig, ReviewRecord, default_adam_config, optimize_fsrs_parameters, predict_retrievability,
};
use studyfrog_srs::params::{Params, params_default};
use studyfrog_store::error::StoreError;
use studyfrog_store::reviews::{TimedReview, load_all_reviews_timed};

mod load_review_records_calibrated;
mod max_observed;

pub use load_review_records_calibrated::*;
pub use max_observed::*;
