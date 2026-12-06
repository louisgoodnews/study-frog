//! Diagnosis of a student's submitted working: the first deviating step and its likely mistake.

use super::mistake::{Mistake, mistake_message};
use super::trace::se_trace;

/// The result of checking a student's working.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnosis {
    /// Index of the first step that deviates, or `None` when all submitted steps are right.
    pub deviates_at: Option<usize>,
    /// The most likely mistake at that step.
    pub mistake: Option<Mistake>,
    /// A sentence the student can read.
    pub message: String,
}

/// Relative tolerance for a value to count as correct.
const CORRECT_TOL: f64 = 0.01;
/// Relative tolerance inside which a deviation is blamed on rounding.
const ROUNDING_TOL: f64 = 0.05;

/// True when `submitted` is within the relative tolerance `tol` of `expected`.
fn close(submitted: f64, expected: f64, tol: f64) -> bool {
    (submitted - expected).abs() <= tol * expected.abs().max(1e-12)
}

/// The mistake behind a wrong value at step `index`, judged against the other candidate forms.
fn classify(index: usize, submitted: f64, s_x: f64, r_xx: f64) -> Mistake {
    let one_minus = 1.0 - r_xx;
    let root = one_minus.sqrt();
    let expected = [one_minus, root, s_x * root][index.min(2)];
    let candidates: [(f64, Mistake); 3] = match index {
        0 => [
            (r_xx - 1.0, Mistake::InvertedSubtraction),
            (f64::NAN, Mistake::Unexplained),
            (f64::NAN, Mistake::Unexplained),
        ],
        1 => [
            (one_minus, Mistake::ForgotRoot),
            (f64::NAN, Mistake::Unexplained),
            (f64::NAN, Mistake::Unexplained),
        ],
        _ => [
            (s_x * one_minus, Mistake::ForgotRoot),
            (s_x * s_x * root, Mistake::UsedVariance),
            (f64::NAN, Mistake::Unexplained),
        ],
    };
    for (value, mistake) in candidates {
        if value.is_finite() && close(submitted, value, CORRECT_TOL) {
            return mistake;
        }
    }
    if close(submitted, expected, ROUNDING_TOL) {
        Mistake::Rounding
    } else {
        Mistake::Unexplained
    }
}

/// Check the student's submitted intermediate values, in trace order, against the correct trace.
/// Steps after the first deviation are not judged, since they depend on it.
pub fn diagnose_se(s_x: f64, r_xx: f64, submitted: &[f64]) -> Diagnosis {
    let trace = se_trace(s_x, r_xx);
    for (i, (step, &value)) in trace.iter().zip(submitted).enumerate() {
        if !close(value, step.value, CORRECT_TOL) {
            let mistake = classify(i, value, s_x, r_xx);
            return Diagnosis {
                deviates_at: Some(i),
                mistake: Some(mistake),
                message: mistake_message(mistake).to_owned(),
            };
        }
    }
    Diagnosis {
        deviates_at: None,
        mistake: None,
        message: "All steps are correct.".to_owned(),
    }
}
