use super::*;

#[test]
pub(super) fn a_countdown_shows_the_time_left_warns_in_text_and_ends_by_itself_without_rating_the_item_on_screen()
 {
    let mut m = running(Pacing::Countdown(120));
    assert_eq!(clock(&m), Some(("Time left 02:00".into(), None)));
    m.state.now = 30.0;
    assert_eq!(clock(&m).unwrap().0, "Time left 01:30");
    m.state.now = 70.0;
    assert_eq!(
        clock(&m),
        Some(("Time left 00:50".into(), Some(Warning::OneMinute)))
    );
    m.state.now = 111.0;
    assert_eq!(
        clock(&m),
        Some(("Time left 00:09".into(), Some(Warning::TenSeconds)))
    );
    let mut h = harness(running(Pacing::Countdown(60)));
    h.run_steps(3);
    assert!(h.query_by_label_contains("Time left").is_some());
    assert!(
        h.query_by_label("One minute left").is_some(),
        "a minute or less is announced in words"
    );
    assert_all_named(&h, "run with a warning");

    let mut m = running(Pacing::Countdown(120));
    m.state.now = 10.0;
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Flip)),
    );
    m.state.now = 119.0;
    assert!(
        apply(&mut m, Msg::Vault(MsgVault::Tick))
            .iter()
            .all(|e| !matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. }))),
        "time is not up yet"
    );
    m.state.now = 120.5;
    let fx = apply(&mut m, Msg::Vault(MsgVault::Tick));
    let run = m.state.rehearse.run.as_ref().unwrap();
    assert_eq!(
        run.session.run.state,
        RunState::Finished,
        "the tick ended the run"
    );
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. })))
    );
    assert!(
        run.events
            .iter()
            .any(|e| format!("{:?}", e.kind).contains("TimeUp"))
    );
    assert!(
        !run.events
            .iter()
            .any(|e| format!("{:?}", e.kind).contains("Rated")),
        "the item on screen was not rated"
    );
    let late = apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Rate(Rating::Good))),
    );
    assert!(
        late.iter()
            .all(|e| !matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. }))),
        "no rating after the end"
    );
}

#[test]
pub(super) fn a_count_up_shows_the_time_used_and_a_free_run_shows_no_clock_and_a_pause_stops_the_clock()
 {
    let mut m = running(Pacing::CountUp);
    m.state.now = 65.0;
    assert_eq!(clock(&m), Some(("Time used 01:05".into(), None)));
    assert_eq!(clock(&running(Pacing::Free)), None);
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Pause)),
    );
    m.state.now = 500.0;
    assert_eq!(
        clock(&m).unwrap().0,
        "Time used 01:05",
        "a paused clock stands still"
    );
    assert_eq!(mmss(3_599_000), "59:59");
}

#[test]
pub(super) fn the_review_after_a_countdown_says_the_planned_and_the_used_time() {
    let mut m = running(Pacing::Countdown(120));
    m.state.now = 10.0;
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Flip)),
    );
    m.state.now = 20.0;
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Rate(Rating::Good))),
    );
    m.state.now = 121.0;
    apply(&mut m, Msg::Vault(MsgVault::Tick));
    assert_eq!(
        m.state.rehearse.run.as_ref().unwrap().session.run.state,
        RunState::Finished
    );
    let mut h = harness(m);
    h.run_steps(4);
    assert!(
        h.query_all_by_label_contains("Countdown of 02:00, used")
            .count()
            >= 1
    );
    assert!(h.query_all_by_label_contains("answers a minute").count() >= 1);
}
