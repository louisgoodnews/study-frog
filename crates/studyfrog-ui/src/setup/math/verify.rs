//! Checks the working rows typed so far and the final answer against the formula trace. Pure.

use studyfrog_rehearsal::formula_trace::{Diagnosis, diagnose_se, se_trace};

use super::{ANSWER_TOL, Feedback, MathDrill};
use crate::view::help::tr;

/// Check the working rows typed so far (in order) and the final answer.
pub(super) fn check(d: MathDrill) -> MathDrill {
    let submitted: Vec<f64> = d
        .steps
        .iter()
        .map_while(|t| t.trim().parse::<f64>().ok())
        .collect();
    let diagnosis = if submitted.is_empty() {
        Diagnosis {
            deviates_at: None,
            mistake: None,
            message: tr("games-math-need-work"),
        }
    } else {
        diagnose_se(d.exercise.s_x, d.exercise.r_xx, &submitted)
    };
    let correct = se_trace(d.exercise.s_x, d.exercise.r_xx)
        .last()
        .map_or(0.0, |s| s.value);
    let answer_correct = d
        .answer
        .trim()
        .parse::<f64>()
        .is_ok_and(|a| (a - correct).abs() <= ANSWER_TOL * correct.abs().max(0.01));
    MathDrill {
        feedback: Some(Feedback {
            diagnosis,
            answer_correct,
        }),
        ..d
    }
}
