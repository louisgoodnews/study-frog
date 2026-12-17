use super::*;

#[test]
pub(super) fn the_view_shows_the_case_and_the_evaluation() {
    let state = with_case(loaded(vec![case("Short screen")]));
    let state = send(state, CaseMsg::Pick(0, true));
    let state = send(state, CaseMsg::Submit);
    let mut h = harness(open_model_with(state));
    h.run_steps(4);
    for text in [
        "Case 1 of 1",
        "Which instrument should the clinic use?",
        "Check my answer",
        "Choice: the expected one",
    ] {
        assert!(h.query_by_label_contains(text).is_some(), "missing {text}");
    }
    assert!(h.query_all_by_label_contains("Missing").count() >= 1);
}

#[test]
pub(super) fn a_local_model_is_asked_to_check_the_justification() {
    let provider = with_provider("http://localhost:11434");
    let mut state = send(provider, CaseMsg::Pick(0, true));
    let effects = update(&mut state, CaseMsg::Submit);
    assert!(
        view(&state).report.as_ref().is_some_and(|r| !r.from_model),
        "the keyword check shows at once"
    );
    assert!(view(&state).pending);
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::Assistant(EffectAssistant::AgentChat {
                purpose: studyfrog_ui::agent_types::ChatPurpose::Case,
                ..
            })]
        ),
        "{effects:?}"
    );
    let reply = r#"{"choice_valid": true, "criteria_results": [{"criterion_text": "addresses scoring speed", "met": true, "feedback": "Quoted."}, {"criterion_text": "cites criterion validity", "met": false, "feedback": "Missing."}], "caveats": "Check the norms."}"#;
    let state = send(state, CaseMsg::ModelReplied(Ok(reply.to_owned())));
    assert!(view(&state).checked_by_model);
    assert!(
        view(&state)
            .report
            .as_ref()
            .is_some_and(|r| r.from_model && r.choice_valid)
    );
    assert!(!view(&state).pending);
}

#[test]
pub(super) fn an_unreadable_model_reply_keeps_the_keyword_check_and_says_why() {
    let provider = with_provider("http://localhost:11434");
    let mut state = send(provider, CaseMsg::Pick(0, true));
    update(&mut state, CaseMsg::Submit);
    let state = send(state, CaseMsg::ModelReplied(Ok("I cannot say.".to_owned())));
    assert!(!view(&state).checked_by_model);
    assert!(
        view(&state)
            .note
            .as_deref()
            .is_some_and(|n| n.contains("could not check"))
    );
    assert!(view(&state).report.as_ref().is_some_and(|r| !r.from_model));
}
