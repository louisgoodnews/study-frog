use super::*;

#[test]
pub(super) fn a_notification_with_a_target_is_a_link_that_opens_it() {
    let mut list = three();
    list[1].target = Some(NotifyTarget::Screen(Screen::Settings));
    let mut h = harness(model(list));
    h.run_steps(2);
    h.get_by_label("Could not save the subjects: disk full")
        .click();
    h.run_steps(2);
    let state = &h.state().0.state;
    assert_eq!(state.screen, Screen::Settings);
    assert_eq!(state.chrome.menu, None, "the panel closes");
    assert!(
        state
            .chrome
            .notifications
            .iter()
            .find(|n| n.id == 2)
            .unwrap()
            .read
    );
}
