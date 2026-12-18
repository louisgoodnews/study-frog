use super::*;

pub(super) fn q_base(format: ExamItemFormat, prompt: &str, sample: &str) -> GeneratedQuestion {
    GeneratedQuestion {
        format,
        prompt: prompt.to_owned(),
        sample_answer: sample.to_owned(),
        rubric: vec![sample.to_owned()],
        points: 2,
        topic: "Psychometrics".to_owned(),
        options: Vec::new(),
        correct_indices: Vec::new(),
        gap_hints: Vec::new(),
        gap_answers: Vec::new(),
    }
}

pub(super) fn mixed_generated() -> Generated {
    let qs = vec![
        q_base(
            ExamItemFormat::OpenQuestion,
            "Define reliability.",
            "Consistency.",
        ),
        q_base(
            ExamItemFormat::CaseScenario,
            "Case 1: evaluate sample.",
            "Representative sample.",
        ),
        q_base(
            ExamItemFormat::Calculation,
            "Give formula for SE.",
            "SE = s / sqrt(n)",
        ),
        GeneratedQuestion {
            gap_hints: vec![Some("noun".to_owned()), None],
            gap_answers: vec!["consistency".to_owned(), "repeated".to_owned()],
            ..q_base(
                ExamItemFormat::FillInGaps,
                "Reliability is [1] across [2] tests.",
                "consistency; repeated",
            )
        },
        GeneratedQuestion {
            options: vec![
                "Bias".to_owned(),
                "Consistency".to_owned(),
                "Noise".to_owned(),
            ],
            correct_indices: vec![1],
            ..q_base(
                ExamItemFormat::SingleSelect,
                "Which best defines reliability?",
                "Consistency",
            )
        },
        GeneratedQuestion {
            options: vec![
                "Test-retest".to_owned(),
                "Random guessing".to_owned(),
                "Parallel forms".to_owned(),
            ],
            correct_indices: vec![0, 2],
            ..q_base(
                ExamItemFormat::MultipleSelect,
                "Select valid reliability methods.",
                "Test-retest; Parallel forms",
            )
        },
    ];
    let (exam, keys): (_, Vec<AnswerKey>) = assemble("Mixed Klausur", &qs);
    Generated {
        exam,
        keys,
        from_model: 0,
        from_templates: 6,
        rejected: Vec::new(),
        short: Vec::new(),
    }
}

pub(super) fn answering_model(locked: bool) -> studyfrog_ui::model::Model {
    let g = mixed_generated();
    let answers = init_answers(&g.exam);
    let mut m = open_model();
    m.state.screen = Screen::Rehearse;
    m.state.rehearse.mock = Some(MockExamUi {
        title: "Mixed Klausur".to_owned(),
        format_mix: default_format_mix(),
        result: Some(Box::new(g)),
        started: true,
        locked,
        answers,
        ..MockExamUi::default()
    });
    m
}

#[test]
pub(super) fn preview_shows_format_pills_and_start_switches_to_six_format_inputs() {
    let g = mixed_generated();
    let answers = init_answers(&g.exam);
    let mut m = open_model();
    m.state.screen = Screen::Rehearse;
    m.state.rehearse.mock = Some(MockExamUi {
        title: "Mixed Klausur".to_owned(),
        format_mix: default_format_mix(),
        result: Some(Box::new(g)),
        answers,
        ..MockExamUi::default()
    });
    let mut h = harness(m);
    h.run_steps(2);
    assert!(h.query_by_label("Fill in the gaps").is_some());
    assert!(h.query_by_label("Single select").is_some());
    assert!(h.query_by_label("Multiple select").is_some());
    h.get_by_label("Start the exam").click();
    h.run_steps(2);
    assert!(h.state().0.state.rehearse.mock.as_ref().unwrap().started);
}
