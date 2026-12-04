//! Case studies as question files (STORY-0179). A case is a question whose prompt is the vignette and
//! whose accepted answers are the expected choices, so a reader of plain questions still sees a
//! question with its rubric. The decision and the options are extra front-matter lines. Pure.

use studyfrog_core::items::DEFAULT_MIN_SCORE;
use studyfrog_core::meta::Meta;
use studyfrog_md::doc::{Doc, QuestionDoc};
use studyfrog_md::extra::{extra_value, with_extra};
use studyfrog_rehearsal::case_study::{CaseStudyItem, validate_case_study};

/// Separates the options in the `options` line.
const OPTION_SEP: &str = " | ";
/// Front-matter key of the decision prompt.
const DECISION_KEY: &str = "decision";
/// Front-matter key of the options; its presence marks a question as a case study.
const OPTIONS_KEY: &str = "options";

/// The question document of a case study. The reference answer is a line naming the expected choices.
pub fn case_to_question(c: &CaseStudyItem, meta: Meta) -> Doc {
    let doc = Doc::Question(QuestionDoc {
        meta,
        prompt: c.vignette.trim().to_owned(),
        reference: format!("Expected: {}", c.expected_choices.join(", ")),
        accepted: c.expected_choices.clone(),
        rubric: c.rubric_criteria.clone(),
        min_score: DEFAULT_MIN_SCORE,
        extra: Vec::new(),
    });
    let doc = with_extra(&doc, DECISION_KEY, Some(&single_line(&c.decision_prompt)));
    with_extra(&doc, OPTIONS_KEY, Some(&c.options.join(OPTION_SEP)))
}

/// The value as one line of front matter: line breaks become spaces.
fn single_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The case study a question document holds: `Ok(None)` for a plain question, `Err` for a case study
/// that is not well formed.
pub fn case_from_doc(doc: &Doc) -> Result<Option<CaseStudyItem>, String> {
    let Doc::Question(q) = doc else {
        return Ok(None);
    };
    let Some(options) = extra_value(doc, OPTIONS_KEY) else {
        return Ok(None);
    };
    let case = CaseStudyItem {
        vignette: q.prompt.trim().to_owned(),
        decision_prompt: extra_value(doc, DECISION_KEY).unwrap_or_default(),
        options: options
            .split(OPTION_SEP)
            .map(|o| o.trim().to_owned())
            .collect(),
        expected_choices: q.accepted.clone(),
        rubric_criteria: q.rubric.clone(),
    };
    validate_case_study(&case)?;
    Ok(Some(case))
}

#[cfg(test)]
mod tests;
