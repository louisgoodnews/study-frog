//! Building a mock exam from curriculum chunks (STORY-0186, STORY-0207): format plan and grounding filter.
#![allow(clippy::unwrap_used)]

use studyfrog_rehearsal::curriculum::{Chunk, chunk_markdown};
use studyfrog_rehearsal::curriculum_build::{
    ExamItemFormat, FormatPlan, GeneratedQuestion, accept, plan,
};
use studyfrog_rehearsal::exam_format::set_plan_count;

fn notes() -> Vec<Chunk> {
    chunk_markdown(
        "# Reliabilität\nReliabilität: consistency of measurement over repeated testing occasions.\nValidität: the degree to which a test measures what it claims to measure.\n\nThe reliability coefficient compares true score variance with observed score variance.\n\ns_e = s_x * sqrt(1 - r_xx)\n",
    )
}

fn gen_open(topic: &str, prompt: &str, sample: &str) -> GeneratedQuestion {
    GeneratedQuestion {
        format: ExamItemFormat::OpenQuestion,
        prompt: prompt.to_owned(),
        sample_answer: sample.to_owned(),
        rubric: vec!["names consistency".to_owned()],
        points: 2,
        topic: topic.to_owned(),
        options: Vec::new(),
        correct_indices: Vec::new(),
        gap_hints: Vec::new(),
        gap_answers: Vec::new(),
    }
}

#[test]
fn the_plan_is_forty_thirty_thirty() {
    let mut expected = FormatPlan::default();
    set_plan_count(&mut expected, ExamItemFormat::OpenQuestion, 4);
    set_plan_count(&mut expected, ExamItemFormat::CaseScenario, 3);
    set_plan_count(&mut expected, ExamItemFormat::Calculation, 3);
    assert_eq!(plan(10), expected);
    assert_eq!(plan(0), FormatPlan::default());
}

#[test]
fn a_question_the_notes_support_is_accepted() {
    let q = gen_open(
        "Reliabilität",
        "What is reliability in terms of consistency?",
        "Consistency of measurement over repeated testing occasions.",
    );
    assert_eq!(accept(&q, &notes()), Ok(()));
}

#[test]
fn an_out_of_syllabus_topic_and_an_invented_answer_are_rejected() {
    let mut q = gen_open(
        "Projektive Verfahren",
        "What is the Rorschach test used for?",
        "Projective personality assessment with inkblots and free association.",
    );
    assert!(
        accept(&q, &notes())
            .unwrap_err()
            .contains("out of syllabus")
    );
    q.topic = "Reliabilität".to_owned();
    assert!(accept(&q, &notes()).unwrap_err().contains("hallucination"));
}

#[test]
fn select_and_gap_questions_validate_format_invariants() {
    let bad_single = GeneratedQuestion {
        format: ExamItemFormat::SingleSelect,
        options: vec!["Consistency of measurement".to_owned()],
        correct_indices: vec![0],
        ..gen_open(
            "Reliabilität",
            "Pick the best definition of reliability.",
            "Consistency of measurement",
        )
    };
    assert!(accept(&bad_single, &notes()).is_err());

    let bad_cloze = GeneratedQuestion {
        format: ExamItemFormat::FillInGaps,
        gap_hints: vec![None],
        gap_answers: vec!["consistency".to_owned()],
        ..gen_open(
            "Reliabilität",
            "Reliabilität is {{c1::consistency}} of measurement.",
            "consistency",
        )
    };
    assert!(accept(&bad_cloze, &notes()).is_err());

    let good_cloze = GeneratedQuestion {
        format: ExamItemFormat::FillInGaps,
        gap_hints: vec![None],
        gap_answers: vec!["consistency".to_owned()],
        ..gen_open(
            "Reliabilität",
            "Reliabilität means [1] of measurement.",
            "consistency of measurement",
        )
    };
    assert_eq!(accept(&good_cloze, &notes()), Ok(()));

    let extra_blank = GeneratedQuestion {
        format: ExamItemFormat::FillInGaps,
        gap_hints: vec![None],
        gap_answers: vec!["consistency".to_owned()],
        ..gen_open(
            "Reliabilität",
            "Reliabilität means [1] of [2] measurement.",
            "consistency of measurement",
        )
    };
    assert!(accept(&extra_blank, &notes()).is_err());

    let non_numeric_blank = GeneratedQuestion {
        format: ExamItemFormat::FillInGaps,
        gap_hints: vec![None],
        gap_answers: vec!["consistency".to_owned()],
        ..gen_open(
            "Reliabilität",
            "Reliabilität means [foo] of measurement.",
            "consistency of measurement",
        )
    };
    assert!(accept(&non_numeric_blank, &notes()).is_err());

    let bracket_text_with_valid_blank = GeneratedQuestion {
        format: ExamItemFormat::FillInGaps,
        gap_hints: vec![None],
        gap_answers: vec!["consistency".to_owned()],
        ..gen_open(
            "Reliabilität",
            "[note] Reliabilität means [1] of measurement.",
            "consistency of measurement",
        )
    };
    assert_eq!(accept(&bracket_text_with_valid_blank, &notes()), Ok(()));
}
