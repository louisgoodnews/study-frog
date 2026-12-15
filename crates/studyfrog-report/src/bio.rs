//! Pure bio summary and review-performance correlation analytics (`EPIC-078`, `STORY-0253`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use studyfrog_core::bio::{BioEvent, BioKind};

mod constants;
mod correlate;
mod prompt;
mod summary;
mod types;

use constants::{DAY_MS, HYDRATION_WINDOW_MS, MEAL_WINDOW_MS};
pub use correlate::correlate_bio_with_reviews;
pub use prompt::should_prompt_kind;
pub use summary::summarize_bio;
pub use types::{BioCorrelation, BioReviewPoint, BioSummary};
