use super::*;

pub(super) fn notes() -> &'static str {
    "# Reliabilität\nReliabilität: consistency of measurement over repeated testing occasions.\n\nThe reliability coefficient compares true score variance with observed score variance.\n\n# Normierung\nStandard scores place a result against the norm group mean and standard deviation.\n"
}

pub(super) fn confirm_open(mut state: State) -> (State, Vec<Effect>) {
    if matches!(state.browser.selection, Selection::Nothing)
        && state.rehearse.form.stacks.is_empty()
    {
        state.browser.selection = Selection::Stack("bio".to_owned());
    }
    let (state, fx) = update(state, MockExamMsg::Open);
    assert!(fx.is_empty());
    assert!(matches!(state.modal, Some(Modal::MockExamFormat(_))));
    update(state, MockExamMsg::FormatModal(FormatModalMsg::Confirm))
}

#[test]
pub(super) fn opening_a_stack_opens_modal_then_asks_for_an_exam() {
    let mut state = State::default();
    state.browser.selection = Selection::Stack("bio".to_owned());
    let (state, effects) = confirm_open(state);
    assert!(state.modal.is_none());
    assert!(state.rehearse.mock.as_ref().is_some_and(|m| m.loading));
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::MockExam(MockExamEffect::Generate {
                source: ExamSource::Notes(Some(f)),
                mix,
                provider: None,
                ..
            })] if f == "bio" && mix.total_questions == EXAM_QUESTIONS
        ),
        "{effects:?}"
    );
}

#[test]
pub(super) fn opening_with_nothing_chosen_says_so() {
    let (state, effects) = update(State::default(), MockExamMsg::Open);
    assert!(effects.is_empty());
    assert!(state.modal.is_none());
    assert!(
        state
            .rehearse
            .mock
            .as_ref()
            .and_then(|m| m.error.clone())
            .is_some()
    );
}

#[test]
pub(super) fn a_made_exam_is_shown_and_its_answers_toggle() {
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let (state, _) = confirm_open(State::default());
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let ui = state.rehearse.mock.clone().unwrap();
    assert!(!ui.loading && ui.result.is_some());
    let (state, _) = update(state, MockExamMsg::ToggleAnswers);
    assert!(state.rehearse.mock.as_ref().unwrap().show_answers);
}

#[test]
pub(super) fn saving_asks_for_the_note_and_the_outcome_is_reported() {
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let (state, _) = confirm_open(State::default());
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let (state, effects) = update(state, MockExamMsg::Save);
    assert!(matches!(
        effects.as_slice(),
        [Effect::MockExam(MockExamEffect::Save { .. })]
    ));
    let (state, _) = update(state, MockExamMsg::Saved(Ok("bio/klausur.md".to_owned())));
    assert!(
        state
            .notice
            .as_ref()
            .is_some_and(|n| n.text.contains("bio/klausur.md"))
    );
    let (state, _) = update(state, MockExamMsg::Saved(Err("disk full".to_owned())));
    assert!(
        state
            .notice
            .as_ref()
            .is_some_and(|n| n.text.contains("disk full"))
    );
}

#[test]
pub(super) fn writing_the_answers_and_finishing_grades_the_exam() {
    use studyfrog_ui::setup::mock_exam::grading::{DEFAULT_PASS_MARK, total};
    let g = generate(
        &studyfrog_rehearsal::curriculum::chunk_markdown(notes()),
        4,
        "Klausur",
        None,
    );
    let keys = g.keys.clone();
    let (state, _) = confirm_open(State::default());
    let (state, _) = update(state, MockExamMsg::Generated(Ok(Box::new(g))));
    let (state, _) = update(state, MockExamMsg::Start);
    assert!(state.rehearse.mock.as_ref().unwrap().started);
    let mut state = state;
    for (i, k) in keys.iter().enumerate() {
        let text = format!("{} {}", k.sample_answer, k.rubric.join(" "));
        state = update(state, MockExamMsg::AnswerText(i, text)).0;
    }
    let (state, _) = update(state, MockExamMsg::Finish);
    let graded = state
        .rehearse
        .mock
        .as_ref()
        .unwrap()
        .graded
        .clone()
        .expect("graded");
    assert_eq!(
        total(&graded, DEFAULT_PASS_MARK).earned,
        total(&graded, DEFAULT_PASS_MARK).possible,
        "{graded:?}"
    );
    assert!(!state.rehearse.mock.as_ref().unwrap().started);
}
