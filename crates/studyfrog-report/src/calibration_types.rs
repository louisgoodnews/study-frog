//! Types and helpers for self-assessment calibration.

use std::collections::BTreeMap;

use studyfrog_core::civil::Date;
use studyfrog_core::diary::{DiaryEntry, RatingValue, rating_standard_score};
use studyfrog_core::review::Rating;

mod constructors;
mod labels;
mod scales;
mod score;
mod types;

pub use constructors::{calibration_review, diary_point, diary_point_from_entry, normalize_rating};
pub use labels::{bias_explanation, bias_label};
pub use scales::CALIBRATION_SCALES;
pub use score::entry_score;
pub use types::{
    CalibrationBias, CalibrationBucket, CalibrationReport, CalibrationReview, DiaryRatingPoint,
};
