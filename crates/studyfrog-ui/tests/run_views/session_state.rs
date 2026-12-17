use super::*;

pub(super) fn session_state(h: &egui_kittest::Harness<'_, common::views::App>) -> RunState {
    h.state()
        .0
        .state
        .rehearse
        .run
        .as_ref()
        .unwrap()
        .session
        .run
        .state
}

pub(super) fn rated(h: &egui_kittest::Harness<'_, common::views::App>) -> Vec<Rating> {
    let run = h.state().0.state.rehearse.run.as_ref().unwrap();
    run.events
        .iter()
        .filter_map(|e| {
            if let EventKind::ItemRated(r) = e.kind {
                Some(r)
            } else {
                None
            }
        })
        .collect()
}

#[test]
pub(super) fn the_prompt_is_shown_then_revealed_then_rated_with_the_mouse() {
    let mut h = harness(running_model(RunMode::Flip));
    h.run_steps(2);
    assert!(
        h.query_by_label("Capital of France?").is_some() && h.query_by_label("1 / 2").is_some()
    );
    assert!(
        h.query_by_label("Paris").is_none(),
        "the answer is hidden until it is revealed"
    );
    assert!(
        h.query_by_label("Good (3)").is_none(),
        "no rating before the reveal"
    );

    h.get_by_label("Show answer (Space)").click();
    h.run_steps(2);
    assert!(h.query_by_label("Paris").is_some());
    h.get_by_label("Good (3)").click();
    h.run_steps(2);
    assert_eq!(rated(&h), [Rating::Good]);
    assert!(
        h.query_by_label("7 x 8?").is_some() && h.query_by_label("2 / 2").is_some(),
        "on to the next item"
    );
    assert!(
        h.state()
            .1
            .iter()
            .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. }))),
        "every step is saved"
    );
}

#[test]
pub(super) fn the_whole_run_can_be_done_from_the_keyboard() {
    let mut h = harness(running_model(RunMode::Flip));
    h.run_steps(2);
    h.key_press(Key::Space);
    h.run_steps(2);
    h.key_press(Key::Num4);
    h.run_steps(2);
    h.key_press(Key::S); // skip the second item
    h.run_steps(2);
    assert_eq!(rated(&h), [Rating::Easy]);
    assert_eq!(session_state(&h), RunState::Finished);
    assert!(h.query_by_label("Run finished").is_some());
    assert!(
        h.query_by_label("Easy: 1").is_some()
            && h.query_by_label("rated").is_some()
            && h.query_by_label("skipped").is_some()
    );
}

#[test]
pub(super) fn escape_stops_the_run_and_the_summary_offers_the_way_back() {
    let mut h = harness(running_model(RunMode::Flip));
    h.run_steps(2);
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert_eq!(session_state(&h), RunState::Aborted);
    assert!(
        h.query_by_label("Run stopped").is_some()
            && h.query_by_label_contains("nothing to rehearse").is_some()
    );
    h.get_by_label("Back to setup").click();
    h.run_steps(2);
    assert!(h.state().0.state.rehearse.run.is_none());
    assert!(
        h.query_by_label("Next: configure").is_some(),
        "back at the first step"
    );
}

#[test]
pub(super) fn pausing_hides_the_question_and_resuming_brings_it_back() {
    let mut h = harness(running_model(RunMode::Flip));
    h.run_steps(2);
    h.key_press(Key::P);
    h.run_steps(2);
    assert_eq!(session_state(&h), RunState::Paused);
    assert!(
        h.query_by_label("Paused").is_some() && h.query_by_label("Capital of France?").is_none()
    );
    h.get_by_label("Resume (P)").click();
    h.run_steps(2);
    assert_eq!(session_state(&h), RunState::Running);
    assert!(h.query_by_label("Capital of France?").is_some());
}
