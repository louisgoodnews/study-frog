use super::*;

#[test]
pub(super) fn finishing_with_no_model_grades_by_the_keyword_check_at_once() {
    use studyfrog_ui::setup::mock_exam::grading::{DEFAULT_PASS_MARK, total};
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let (state, _) = confirm_open(State::default());
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let (state, effects) = update(state, MockExamMsg::Finish);
    assert!(effects.is_empty());
    let ui = state.rehearse.mock.unwrap();
    let graded = ui.graded.expect("graded at once");
    assert!(graded.iter().all(|q| !q.from_model));
    assert_eq!(total(&graded, DEFAULT_PASS_MARK).earned, 0);
}

#[test]
pub(super) fn finishing_with_a_local_model_asks_it_to_grade_and_shows_its_result() {
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let n = g.keys.len();
    let (state, _) = confirm_open(with_selected("http://localhost:11434", false));
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let (state, effects) = update(state, MockExamMsg::Finish);
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::MockExam(MockExamEffect::Grade { answers, .. })] if answers.len() == n
        ),
        "{effects:?}"
    );
    assert!(state.rehearse.mock.as_ref().unwrap().judging);
    let (state, _) = update(state, MockExamMsg::Graded(Vec::new()));
    let ui = state.rehearse.mock.unwrap();
    assert!(!ui.judging && ui.graded.is_some());
}
