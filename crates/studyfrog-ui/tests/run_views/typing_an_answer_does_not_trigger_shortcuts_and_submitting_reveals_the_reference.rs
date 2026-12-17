use super::*;

#[test]
pub(super) fn typing_an_answer_does_not_trigger_shortcuts_and_submitting_reveals_the_reference() {
    let mut h = harness(running_model(RunMode::Answer));
    h.run_steps(2);
    h.get_by_label("Your answer").focus();
    h.get_by_label("Your answer").type_text("paris s 1 p");
    h.run_steps(2);
    assert_eq!(
        session_state(&h),
        RunState::Running,
        "space, S, 1 and P were typed, not interpreted"
    );
    assert_eq!(
        h.state().0.state.rehearse.run.as_ref().unwrap().answer,
        "paris s 1 p"
    );
    assert!(h.query_by_label("Paris").is_none());

    h.get_by_label("Submit answer").click();
    h.run_steps(2);
    let run = h.state().0.state.rehearse.run.as_ref().unwrap();
    assert!(
        run.events
            .iter()
            .any(|e| e.kind == EventKind::AnswerSubmitted("paris s 1 p".into()))
    );
    assert!(
        h.query_by_label("Paris").is_some(),
        "the reference answer is shown for comparison"
    );
}

#[test]
pub(super) fn the_start_button_needs_items_and_asks_for_a_run() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    apply(&mut m, Msg::Rehearsal(MsgRehearsal::PreviewReady(Ok(0))));
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::SetupStep(SetupStep::Review)),
    );
    let mut h = harness(m);
    h.run();
    h.get_by_label("Start rehearsal").click();
    h.run();
    assert!(
        !h.state()
            .1
            .iter()
            .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::StartRun { .. }))),
        "nothing to rehearse, nothing starts"
    );

    apply(
        &mut h.state_mut().0,
        Msg::Rehearsal(MsgRehearsal::PreviewReady(Ok(5))),
    );
    h.run();
    h.get_by_label("Start rehearsal").click();
    h.run_steps(3);
    assert!(
        h.state()
            .1
            .iter()
            .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::StartRun { .. })))
    );
}

#[test]
pub(super) fn every_control_of_every_rehearsal_state_has_an_accessible_name() {
    for mode in [RunMode::Flip, RunMode::Answer] {
        let mut h = harness(running_model(mode));
        h.run_steps(2);
        assert_all_named(&h, "prompt shown");
        h.key_press(Key::Space);
        h.run_steps(2);
        assert_all_named(&h, "answer revealed");
        h.key_press(Key::P);
        h.run_steps(2);
        assert_all_named(&h, "paused");
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert_all_named(&h, "summary");
    }
}
