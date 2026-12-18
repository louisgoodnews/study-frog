use super::*;

pub(super) fn finish_run(h: &mut egui_kittest::Harness<'_, common::views::App>) {
    h.run_steps(2);
    h.key_press(Key::Space); // flip item 1
    h.run_steps(2);
    h.key_press(Key::Num3); // rate item 1 Good
    h.run_steps(2);
    h.key_press(Key::S); // skip item 2 -> run finishes
    h.run_steps(2);
    let state = h
        .state()
        .0
        .state
        .rehearse
        .run
        .as_ref()
        .unwrap()
        .session
        .run
        .state;
    assert_eq!(state, RunState::Finished);
}

#[test]
pub(super) fn prompt_appears_on_run_summary() {
    let mut h = harness(running_model(RunMode::Flip));
    finish_run(&mut h);

    assert!(h.query_by_label("Run finished").is_some());
    assert!(
        h.query_by_label_contains("Log your session in the diary?")
            .is_some()
    );
    assert!(h.query_by_label_contains("Duration:").is_some());
    let run_uid = h
        .state()
        .0
        .state
        .rehearse
        .run
        .as_ref()
        .unwrap()
        .session
        .run
        .uid;
    assert!(h.query_by_label_contains(&format_ulid(run_uid)).is_some());
    assert!(h.query_by_label_contains("items reviewed").is_some());

    assert!(h.query_by_label("Focus & Attention:").is_some());
    assert!(h.query_by_label("Energy level:").is_some());
    assert!(h.query_by_label("Satisfaction & Retention:").is_some());

    assert!(h.query_by_label("Rate Energy level level 4").is_some());
    assert!(h.query_by_label("Reflection:").is_some());
    assert!(h.query_by_label("Save entry (Enter)").is_some());
    assert!(h.query_by_label("More details...").is_some());
    assert!(h.query_by_label("Skip (Esc)").is_some());
}
