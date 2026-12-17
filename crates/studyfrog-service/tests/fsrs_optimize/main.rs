#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Tests for FSRS parameter evaluation metrics and optimization runner.

#[path = "../common/mod.rs"]
mod common;
use common::env;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::fsrs_optimize::{
    calculate_rmse, load_review_records, load_review_records_with_params, reviews_to_records,
    run_fsrs_optimization,
};
use studyfrog_srs::optimizer::{default_adam_config, review_record};
use studyfrog_srs::params::{DEFAULT_WEIGHTS, params_default};
use studyfrog_store::schedule::insert_review;

mod rmse_on_empty_samples_is_zero;
mod sqlite_reviews_integration;
