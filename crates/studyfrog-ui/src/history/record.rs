use super::*;

/// Note the place the user is at now, if it differs from where they were before the update.
pub fn record(state: &mut State, before: Option<Place>) {
    let root = state.vault.as_ref().map(|v| v.root.clone());
    if root != state.history.vault {
        state.history = History {
            vault: root,
            ..History::default()
        };
    }
    let now = place_of(state);
    let Some(now) = now.filter(|n| Some(n) != before.as_ref()) else {
        return;
    };
    note_title(state, &now);
    let h = &mut state.history;
    if h.skip.as_ref() == Some(&now) {
        h.skip = None;
    } else if h.entries.get(h.at) != Some(&now) {
        h.entries.truncate(h.at + 1);
        h.entries.push(now);
        let extra = h.entries.len().saturating_sub(MAX);
        h.entries.drain(..extra);
        h.at = h.entries.len() - 1;
    }
}

/// The message that comes back after the unsaved edits are flushed: go to this place.
pub(in super::super) fn go_msg(index: usize) -> Msg {
    Msg::Chrome(crate::chrome::ChromeMsg::History(HistoryMsg::Go(index)))
}

/// The message that replays opening a stack once the screen is shown.
pub(in super::super) fn replay_stack(folder: String) -> Msg {
    Msg::Browse(MsgBrowse::Select(Selection::Stack(folder)))
}

/// The message that replays opening an item once the screen is shown.
pub(in super::super) fn replay_item(uid: Uid) -> Msg {
    Msg::Browse(MsgBrowse::OpenItem(uid))
}

/// Stores `msg` to be replayed later, replacing any message already waiting.
pub(in super::super) fn set_replay(state: &mut State, msg: Msg) {
    state.replay = Some(Box::new(msg));
}

/// Handle Back, Forward and a jump. The change is applied in place by [`apply`].
pub fn update(state: &mut State, msg: HistoryMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies Back, Forward or a jump to the state and returns its effects.
pub(in super::super) fn apply(state: &mut State, msg: HistoryMsg) -> Vec<Effect> {
    let at = state.history.at;
    match msg {
        HistoryMsg::Back if can_back(&state.history) => go_in_place(state, at - 1),
        HistoryMsg::Forward if can_forward(&state.history) => go_in_place(state, at + 1),
        HistoryMsg::Go(i) => go_in_place(state, i),
        _ => Vec::new(),
    }
}
