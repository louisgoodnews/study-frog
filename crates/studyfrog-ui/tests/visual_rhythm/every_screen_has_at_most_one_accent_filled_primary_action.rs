use super::*;

#[test]
pub(super) fn every_screen_has_at_most_one_accent_filled_primary_action() {
    let screens = [
        Screen::Home,
        Screen::Library,
        Screen::Rehearse,
        Screen::Settings,
        Screen::Help,
        Screen::Calendar,
        Screen::Board,
        Screen::Reports,
        Screen::Diary,
        Screen::Agent,
        Screen::Prompts,
        Screen::Achievements,
        Screen::Graph,
        Screen::Folders,
        Screen::Homework,
    ];
    for s in screens {
        let mut m = open_model();
        m.state.toasts.clear();
        apply(&mut m, Msg::Vault(MsgVault::Navigate(s)));
        assert!(count_on(m) <= 1, "{s:?} shows more than one primary action");
    }
    let mut stack = open_model();
    apply(
        &mut stack,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("fr".into()))),
    );
    assert!(count_on(stack) <= 1, "the stack page");
    assert!(count_on(running_model(RunMode::Flip)) <= 1, "a run");
    assert!(count_on(running_model(RunMode::Answer)) <= 1, "a typed run");
}
