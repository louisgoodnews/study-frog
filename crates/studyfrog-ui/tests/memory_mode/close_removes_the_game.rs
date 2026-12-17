use super::*;

#[test]
pub(super) fn close_removes_the_game() {
    let mut state = State::default();
    state.browser.selection = Selection::Inbox;
    let (state, _) = send(state, MemoryMsg::Start);
    let (state, _) = send(state, MemoryMsg::Close);
    assert!(state.rehearse.memory.is_none());
}

#[test]
pub(super) fn a_countdown_ends_in_a_timeout_after_its_limit() {
    let mut state = started_on("s", MemoryTimer::TimeAttack(60), 4);
    state.wall_ms += 61_000;
    let (state, _) = send(state, MemoryMsg::Clock);
    let session = memory(&state).session.clone().expect("a game");
    assert_eq!(session.outcome, Some(MemoryOutcome::TimedOut));
}
