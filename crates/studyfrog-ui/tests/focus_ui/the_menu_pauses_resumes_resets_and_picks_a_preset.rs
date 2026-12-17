use super::*;

#[test]
pub(super) fn the_menu_pauses_resumes_resets_and_picks_a_preset() {
    let mut m = running();
    m.state.recall.focus.banked = 30.0;
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label_contains("Focus 2").click();
    h.run_steps(2);
    h.get_by_label("Pause the timer").click();
    h.run_steps(2);
    assert!(h.state().0.state.recall.focus.since.is_none(), "paused");
    h.get_by_label("Resume the timer").click();
    h.run_steps(2);
    assert!(h.state().0.state.recall.focus.since.is_some(), "resumed");
    h.get_by_label("50 / 10").click();
    h.run_steps(2);
    assert_eq!(h.state().0.state.recall.focus.preset.work, 50);
    h.get_by_label("Reset the timer").click();
    h.run_steps(2);
    assert!(studyfrog_ui::focus_timer::is_idle(
        &h.state().0.state.recall.focus
    ));
}
