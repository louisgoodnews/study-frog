//! Step-by-step trace of the standard error of measurement, and a diagnosis of a student's working
//! (STORY-0183). Pure: the student's intermediate values are compared with the correct trace, and
//! the first step that deviates is named with the most likely mistake.

mod diagnosis;
mod mistake;
mod trace;
mod verdict;

pub use diagnosis::{Diagnosis, diagnose_se};
pub use mistake::{Mistake, mistake_message};
pub use trace::{StepOp, TraceStep, se_trace};
pub use verdict::{Verdict, verdict};
