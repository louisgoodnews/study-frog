use super::*;

pub(super) fn notes() -> &'static str {
    "# Reliabilität\nReliabilität: consistency of measurement over repeated testing occasions.\n\nThe reliability coefficient compares true score variance with observed score variance.\n\n# Normierung\nStandard scores place a result against the norm group mean and standard deviation.\n"
}

pub(super) fn provider(url: &str, allowed: bool) -> studyfrog_agent::provider::Provider {
    studyfrog_agent::provider::Provider {
        name: "p".to_owned(),
        protocol: studyfrog_agent::provider::Protocol::Ollama,
        base_url: url.to_owned(),
        model: "m".to_owned(),
        allowed,
    }
}

pub(super) fn with_selected(url: &str, allowed: bool) -> State {
    let mut state = State::default();
    state.browser.selection = Selection::Stack("bio".to_owned());
    state.agent.connections.providers = vec![provider(url, allowed)];
    state.agent.selected = Some("p".to_owned());
    state
}

pub(super) fn confirm_open(mut state: State) -> (State, Vec<Effect>) {
    if matches!(state.browser.selection, Selection::Nothing) {
        state.browser.selection = Selection::Stack("bio".to_owned());
    }
    let (state, fx) = update(state, MockExamMsg::Open);
    assert!(fx.is_empty());
    assert!(matches!(state.modal, Some(Modal::MockExamFormat(_))));
    update(state, MockExamMsg::FormatModal(FormatModalMsg::Confirm))
}

#[test]
pub(super) fn with_no_model_selected_the_exam_says_it_is_made_from_templates() {
    let mut s = State::default();
    s.browser.selection = Selection::Stack("bio".to_owned());
    let (state, effects) = confirm_open(s);
    let note = state.rehearse.mock.as_ref().and_then(|m| m.note.clone());
    assert!(note.is_some_and(|n| n.contains("No model is selected")));
    assert!(matches!(
        effects.as_slice(),
        [Effect::MockExam(MockExamEffect::Generate {
            provider: None,
            ..
        })]
    ));
}

#[test]
pub(super) fn a_remote_model_that_may_not_see_the_notes_is_not_sent_them() {
    let (state, effects) = confirm_open(with_selected("https://api.example.com/v1", false));
    assert!(
        state
            .rehearse
            .mock
            .as_ref()
            .and_then(|m| m.note.clone())
            .is_some_and(|n| n.contains("remote"))
    );
    assert!(matches!(
        effects.as_slice(),
        [Effect::MockExam(MockExamEffect::Generate {
            provider: None,
            ..
        })]
    ));
}

#[test]
pub(super) fn a_local_model_writes_the_exam_and_no_note_is_needed() {
    let (state, effects) = confirm_open(with_selected("http://localhost:11434", false));
    assert!(state.rehearse.mock.as_ref().unwrap().note.is_none());
    assert!(matches!(
        effects.as_slice(),
        [Effect::MockExam(MockExamEffect::Generate {
            provider: Some(_),
            ..
        })]
    ));
}

#[test]
pub(super) fn a_lecture_pdf_is_listed_then_configured_then_made_into_an_exam() {
    let (state, effects) = update(State::default(), MockExamMsg::OpenSlides);
    assert!(matches!(
        effects.as_slice(),
        [Effect::MockExam(MockExamEffect::ListSlides)]
    ));
    let list = vec![SlideChoice {
        path: "folien/norm.pdf".to_owned(),
        title: "Normierung".to_owned(),
    }];
    let (state, _) = update(state, MockExamMsg::Slides(Ok(list.clone())));
    assert_eq!(state.rehearse.mock.as_ref().unwrap().slides, Some(list));
    let (state, effects) = update(state, MockExamMsg::FromSlide("folien/norm.pdf".to_owned()));
    assert!(effects.is_empty());
    assert!(matches!(state.modal, Some(Modal::MockExamFormat(_))));
    let (state, effects) = update(state, MockExamMsg::FormatModal(FormatModalMsg::Confirm));
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::MockExam(MockExamEffect::Generate { source: ExamSource::Slide(p), title, .. })]
                if p == "folien/norm.pdf" && title == "Mock exam: norm.pdf"
        ),
        "{effects:?}"
    );
    assert!(state.rehearse.mock.as_ref().unwrap().loading);
}

#[test]
pub(super) fn a_failed_pdf_listing_says_why() {
    let (state, _) = update(State::default(), MockExamMsg::OpenSlides);
    let (state, _) = update(
        state,
        MockExamMsg::Slides(Err("no vault is open".to_owned())),
    );
    let ui = state.rehearse.mock.unwrap();
    assert!(!ui.loading && ui.error.as_deref() == Some("no vault is open"));
}
