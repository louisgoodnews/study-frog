//! Reads the teacher's JSON reply as a grade, matching each rubric point by its text.

use serde::Deserialize;

use super::{Grade, grade_of};
use crate::rubric_eval::{CriterionResult, json_span};

/// The JSON reply as the wire carries it.
#[derive(Deserialize)]
struct Wire {
    criteria: Vec<WireCriterion>,
    summary: String,
}

/// One rubric point's judgement as the wire carries it.
#[derive(Deserialize)]
struct WireCriterion {
    criterion: String,
    met: bool,
    #[serde(default)]
    feedback: String,
}

/// Reads the teacher's reply as a grade. Each rubric point is matched by its text (ignoring case); a
/// point the reply does not mention is counted as not met. Refused when there is no JSON object, the
/// summary is blank, or the reply names none of the rubric points. The caller then uses the keyword check.
pub fn parse_grade(reply: &str, rubric: &[String]) -> Result<Grade, String> {
    let json = json_span(reply).ok_or_else(|| "the reply had no JSON object".to_owned())?;
    let wire: Wire =
        serde_json::from_str(json).map_err(|e| format!("the reply is not valid: {e}"))?;
    let summary = wire.summary.trim();
    if summary.is_empty() {
        return Err("the reply has no summary".to_owned());
    }
    let found: Vec<Option<&WireCriterion>> = rubric
        .iter()
        .map(|point| {
            wire.criteria
                .iter()
                .find(|w| w.criterion.trim().eq_ignore_ascii_case(point.trim()))
        })
        .collect();
    if found.iter().all(Option::is_none) {
        return Err("the reply names none of the rubric points".to_owned());
    }
    let criteria: Vec<CriterionResult> = rubric
        .iter()
        .zip(found)
        .map(|(point, w)| criterion_from(point, w))
        .collect();
    Ok(grade_of(criteria, summary.to_owned(), true, None))
}

/// The result of one rubric point, from the model's judgement of it, or not met when there is none.
fn criterion_from(point: &str, judgement: Option<&WireCriterion>) -> CriterionResult {
    match judgement {
        Some(w) => CriterionResult {
            criterion: point.to_owned(),
            met: w.met,
            checked: true,
            feedback: w.feedback.clone(),
        },
        None => CriterionResult {
            criterion: point.to_owned(),
            met: false,
            checked: true,
            feedback: "Not assessed by the model.".to_owned(),
        },
    }
}
