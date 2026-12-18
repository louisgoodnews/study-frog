use super::*;

#[test]
pub(super) fn stray_keys_are_ignored_and_pausing_stops_the_clock() {
    let (mut m, mut w, _vault) = ready("stray", Preset::EverythingInOrder);
    start(&mut m, &mut w);
    press(&mut m, &mut w, 101.0, Action::Rate(Good)); // not revealed yet
    press(&mut m, &mut w, 101.5, Action::Resume); // not paused
    assert_eq!(m.state.rehearse.run.as_ref().unwrap().latencies.len(), 0);
    press(&mut m, &mut w, 102.0, Action::Pause);
    press(&mut m, &mut w, 110.0, Action::Resume);
    press(&mut m, &mut w, 111.0, Action::Flip);
    let l = m.state.rehearse.run.as_ref().unwrap().latencies[0];
    assert_eq!(l.ms, 3000, "11 s on screen minus 8 s paused");
}

#[test]
pub(super) fn stopping_aborts_the_run_and_leaving_returns_to_setup_with_a_fresh_count() {
    let (mut m, mut w, _vault) = ready("stop", Preset::Shuffled);
    start(&mut m, &mut w);
    press(&mut m, &mut w, 101.0, Action::Abort);
    let run = m.state.rehearse.run.as_ref().unwrap();
    assert_eq!(run.session.run.state, RunState::Aborted);
    assert_eq!(
        count(&w, "SELECT COUNT(*) FROM run WHERE state = 'aborted'"),
        1
    );

    let fx = apply(&mut m, Msg::Rehearsal(MsgRehearsal::LeaveRun));
    assert!(
        m.state.rehearse.run.is_none()
            && matches!(
                &fx[..],
                [Effect::Rehearsal(EffectRehearsal::PreviewQueue { .. })]
            )
    );
    assert!(
        apply(&mut m, Msg::Rehearsal(MsgRehearsal::LeaveRun)).is_empty(),
        "nothing to leave any more"
    );
}

#[test]
pub(super) fn a_run_cannot_be_started_twice_or_with_an_invalid_form_or_no_items() {
    let (mut m, mut w, _vault) = ready("guard", Preset::Spaced);
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::Setup(SetupEdit::Limit("x".into()))),
    );
    let fx = apply(&mut m, Msg::Rehearsal(MsgRehearsal::StartRunClicked));
    assert!(
        fx.iter().all(|e| matches!(e, Effect::Notifications(_))),
        "an invalid form does not start: {fx:?}"
    );
    assert!(m.state.notice.as_ref().unwrap().text.contains("limit"));
    let fx = apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::Setup(SetupEdit::Limit("".into()))),
    );
    run_to_idle(&mut m, &mut w, fx);
    start(&mut m, &mut w);
    assert!(
        apply(&mut m, Msg::Rehearsal(MsgRehearsal::StartRunClicked)).is_empty(),
        "a run is already on screen"
    );
}

#[test]
pub(super) fn an_item_that_cannot_be_loaded_is_shown_as_a_problem_and_the_run_continues() {
    let (mut m, mut w, vault) = ready("missing", Preset::EverythingInOrder);
    std::fs::remove_file(vault.path.join("french/a.md")).unwrap();
    start(&mut m, &mut w);
    assert!(
        m.state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("Could not load")
    );
    let run = m.state.rehearse.run.as_ref().unwrap();
    let first = studyfrog_rehearsal::session::current_item(&run.session).unwrap();
    assert!(run.content[&first].prompt.contains("could not be loaded"));
    press(&mut m, &mut w, 101.0, Action::Skip);
    assert!(
        awaiting_reveal(m.state.rehearse.run.as_ref().unwrap()),
        "on to the next item"
    );
}
