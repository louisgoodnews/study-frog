#![allow(clippy::unwrap_used)]
use super::*;

fn sample() -> CaseStudyItem {
    CaseStudyItem {
        vignette: "A clinic wants a short screen for anxiety. Staff are rushed and the test must be quick to score.".to_owned(),
        decision_prompt: "Which instrument should the clinic use?".to_owned(),
        options: vec!["Short screen".to_owned(), "Full interview".to_owned(), "Self-report scale".to_owned()],
        expected_choices: vec!["Short screen".to_owned()],
        rubric_criteria: vec!["addresses scoring speed".to_owned(), "cites criterion validity".to_owned()],
    }
}

#[test]
fn a_case_round_trips_through_its_question_document() {
    let meta = Meta {
        uid: studyfrog_core::uid::Uid(7),
        title: "Screen".to_owned(),
        tags: Vec::new(),
        aliases: Vec::new(),
        created: None,
        updated: None,
    };
    let doc = case_to_question(&sample(), meta);
    assert_eq!(case_from_doc(&doc).unwrap(), Some(sample()));
}

#[test]
fn a_plain_question_is_not_a_case() {
    let meta = Meta {
        uid: studyfrog_core::uid::Uid(8),
        title: "Plain".to_owned(),
        tags: Vec::new(),
        aliases: Vec::new(),
        created: None,
        updated: None,
    };
    let doc = Doc::Question(QuestionDoc {
        meta,
        prompt: "What is validity?".to_owned(),
        reference: "Whether it measures the construct.".to_owned(),
        accepted: Vec::new(),
        rubric: Vec::new(),
        min_score: DEFAULT_MIN_SCORE,
        extra: Vec::new(),
    });
    assert_eq!(case_from_doc(&doc).unwrap(), None);
}
