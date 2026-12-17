use super::*;

#[test]
pub(super) fn an_unwritten_exam_earns_nothing() {
    use studyfrog_ui::setup::mock_exam::grading::{DEFAULT_PASS_MARK, total};
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let (state, _) = confirm_open(State::default());
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let (state, _) = update(state, MockExamMsg::Finish);
    let graded = state
        .rehearse
        .mock
        .as_ref()
        .unwrap()
        .graded
        .clone()
        .unwrap();
    assert_eq!(total(&graded, DEFAULT_PASS_MARK).earned, 0);
    assert_eq!(total(&graded, DEFAULT_PASS_MARK).word, "Nicht bestanden");
}

#[test]
pub(super) fn the_exam_is_made_from_the_stack_ticked_in_the_setup_and_names_it() {
    let mut state = State {
        vault: Some(common::views::vault_with_stacks(&[(1, "bio"), (2, "diag")])),
        ..State::default()
    };
    state.rehearse.form.stacks = vec![Uid(2)];
    state.browser.selection = Selection::Stack("bio".to_owned());
    let (state, effects) = confirm_open(state);
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::MockExam(MockExamEffect::Generate { source: ExamSource::Notes(Some(f)), title, .. })]
                if f == "diag" && title.contains("diag")
        ),
        "{effects:?}"
    );
    assert!(
        state
            .rehearse
            .mock
            .as_ref()
            .is_some_and(|m| m.title.contains("diag"))
    );
}

#[test]
pub(super) fn the_pass_mark_is_a_setting_of_the_exam_that_moves_the_verdict_and_is_clamped() {
    use studyfrog_rehearsal::grade::grade_label;
    use studyfrog_ui::setup::mock_exam::MockExamUi;
    use studyfrog_ui::setup::mock_exam::grading::{
        DEFAULT_PASS_MARK, Graded, GradingEngine, clamp_pass_mark, pass_mark_of, total,
    };
    let one = Graded {
        format: ExamItemFormat::OpenQuestion,
        topic: "Test".to_owned(),
        prompt: "Question".to_owned(),
        answer: String::new(),
        sample_answer: String::new(),
        points_made: Vec::new(),
        possible: 10,
        earned: 6,
        counted: true,
        from_model: false,
        engine: GradingEngine::WordOverlap,
        caveat: None,
    };
    let mut state = State::default();
    state.rehearse.mock = Some(MockExamUi {
        graded: Some(vec![one.clone()]),
        ..MockExamUi::default()
    });
    let ui = state.rehearse.mock.clone().unwrap();
    assert_eq!(pass_mark_of(&ui), DEFAULT_PASS_MARK);
    assert_eq!(
        grade_label(total(std::slice::from_ref(&one), pass_mark_of(&ui)).grade),
        "3.3"
    );
    let (state, effects) = update(state, MockExamMsg::SetPassMark(65.0));
    assert!(effects.is_empty());
    let ui = state.rehearse.mock.clone().unwrap();
    assert_eq!(pass_mark_of(&ui), 65.0);
    let graded = ui.graded.clone().unwrap();
    assert_eq!(grade_label(total(&graded, pass_mark_of(&ui)).grade), "5.0");
    assert_eq!(grade_label(total(&graded, DEFAULT_PASS_MARK).grade), "3.3");
    let (state, _) = update(state, MockExamMsg::SetPassMark(250.0));
    assert_eq!(pass_mark_of(state.rehearse.mock.as_ref().unwrap()), 100.0);
    let (state, _) = update(state, MockExamMsg::SetPassMark(0.0));
    assert_eq!(pass_mark_of(state.rehearse.mock.as_ref().unwrap()), 1.0);
    assert_eq!(clamp_pass_mark(f32::NAN), DEFAULT_PASS_MARK);
    let _ = ExamAnswer::default();
}
