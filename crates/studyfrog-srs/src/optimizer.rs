//! Adam gradient descent optimizer for FSRS parameters.
//!
//! Fits FSRS parameters to historical review logs by minimizing binary
//! cross-entropy log-loss with L2 shrinkage toward published default priors.

mod adam;
mod bounds;
mod curve;
mod loss;
mod records;

pub use adam::{AdamConfig, OptimizationResult, default_adam_config, optimize_fsrs_parameters};
pub use bounds::{PARAM_LOWER_BOUNDS, PARAM_UPPER_BOUNDS, clamp_weights};
pub use curve::predict_retrievability;
pub use loss::{binary_cross_entropy_loss, compute_numerical_gradients};
pub use records::{ReviewRecord, review_record, review_record_from_rating};
