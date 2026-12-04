#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn a_case_in_an_exam_shows_its_decision_and_every_option() {
    let case = CaseStudyItem {
        vignette: "A clinic needs a screen for anxiety in its intake.".to_owned(),
        decision_prompt: "Which instrument should the clinic use?".to_owned(),
        options: vec![
            "Short screen".to_owned(),
            "Full interview".to_owned(),
            "Self-report scale".to_owned(),
        ],
        expected_choices: vec!["Short screen".to_owned()],
        rubric_criteria: vec!["addresses the time available".to_owned()],
    };
    let lines = case_lines(&case);
    assert_eq!(lines[0], "Which instrument should the clinic use?");
    assert_eq!(lines[1], "- Short screen");
    assert_eq!(lines[3], "- Self-report scale");
    assert!(lines.last().is_some_and(|l| l.contains("written answer")));
}
