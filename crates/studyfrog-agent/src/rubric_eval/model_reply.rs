//! Reads the local model's JSON judgement of an answer, and finds the JSON object inside its reply.

use serde::Deserialize;

use super::{CriterionResult, EvalReport, overall_pct};

/// The JSON report as the model writes it.
#[derive(Deserialize)]
struct WireReport {
    choice_valid: bool,
    criteria_results: Vec<WireCriterion>,
    #[serde(default)]
    caveats: Option<String>,
}

/// One criterion judgement as the model writes it.
#[derive(Deserialize)]
struct WireCriterion {
    criterion_text: String,
    met: bool,
    #[serde(default)]
    feedback: String,
}

/// Parse the model's JSON (`choice_valid` and `criteria_results`, each with `criterion_text`,
/// `met` and `feedback`). Results are matched to the rubric by text, ignoring case; a criterion
/// the model did not mention is reported as not met.
pub fn parse_model_report(json: &str, rubric: &[String]) -> Result<EvalReport, String> {
    let wire: WireReport =
        serde_json::from_str(json).map_err(|e| format!("the model's answer is not valid: {e}"))?;
    let criteria: Vec<CriterionResult> = rubric
        .iter()
        .map(|criterion| {
            let found = wire.criteria_results.iter().find(|w| {
                w.criterion_text
                    .trim()
                    .eq_ignore_ascii_case(criterion.trim())
            });
            match found {
                Some(w) => CriterionResult {
                    criterion: criterion.clone(),
                    met: w.met,
                    checked: true,
                    feedback: w.feedback.clone(),
                },
                None => CriterionResult {
                    criterion: criterion.clone(),
                    met: false,
                    checked: true,
                    feedback: "Not assessed by the model.".to_owned(),
                },
            }
        })
        .collect();
    Ok(EvalReport {
        choice_valid: wire.choice_valid,
        overall_pct: overall_pct(wire.choice_valid, &criteria),
        criteria,
        from_model: true,
        caveats: wire.caveats.filter(|c| !c.trim().is_empty()),
    })
}

/// The part of a model reply that is the JSON object: from its first `{` to its last `}`.
pub fn json_span(reply: &str) -> Option<&str> {
    let start = reply.find('{')?;
    let end = reply.rfind('}')?;
    (start < end).then(|| &reply[start..=end])
}
