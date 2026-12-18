use super::*;

/// Keep every new notice in the list, and read the vault's stored list when a vault has just opened. Call after
/// each update with the notice from before it.
pub fn track(before: &Option<Notice>, state: &mut State) -> Vec<Effect> {
    let mut effects = Vec::new();
    let root = state.vault.as_ref().map(|v| v.root.clone());
    if root != state.chrome.notify_vault {
        if state.chrome.notify_vault.is_some() {
            state.chrome.notifications.clear();
            state.chrome.next_id = 1;
        }
        state.chrome.notify_loaded = false;
        if root.is_some() {
            effects.push(Effect::Notifications(NotifyEffect::Load));
        }
        state.chrome.notify_vault = root;
    }
    let Some(n) = state.notice.clone().filter(|n| Some(n) != before.as_ref()) else {
        return effects;
    };
    let target = state
        .notice_link
        .as_ref()
        .filter(|(text, _)| *text == n.text)
        .map(|(_, uid)| NotifyTarget::Item(*uid));
    effects.extend(push_in_place(state, (n.kind, n.text), target));
    effects
}

/// The stored list arrived: it comes first and what was raised meanwhile follows, and is stored now.
/// Keep what the store read back: ids renumbered after the last one held, and the ones too old dropped.
pub fn loaded(state: &mut State, result: Result<Vec<Notification>, String>) -> Vec<Effect> {
    let mut kept = result.unwrap_or_default();
    kept.retain(|n| n.at_ms >= state.wall_ms - MAX_AGE_MS);
    let mut next = kept.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    let mut effects = vec![Effect::Notifications(NotifyEffect::Prune)];
    for mut n in std::mem::take(&mut state.chrome.notifications) {
        n.id = next;
        next += 1;
        effects.push(Effect::Notifications(NotifyEffect::Add(n.clone())));
        kept.push(n);
    }
    kept.sort_by_key(|n| (n.at_ms, n.id));
    (
        state.chrome.notifications,
        state.chrome.next_id,
        state.chrome.notify_loaded,
    ) = (kept, next, true);
    effects
}

/// Returns the effect that stores a notification change when notifications are saved, or no effects otherwise.
pub(in super::super) fn stored(state: &State, op: NotifyEffect) -> Vec<Effect> {
    if persisting(state) {
        vec![Effect::Notifications(op)]
    } else {
        Vec::new()
    }
}

/// Handle what the user did in the panel, applied in place to the state.
pub fn apply(state: &mut State, msg: NotifyMsg) -> Vec<Effect> {
    match msg {
        NotifyMsg::MarkRead(id, read) => {
            state
                .chrome
                .notifications
                .iter_mut()
                .filter(|n| n.id == id)
                .for_each(|n| n.read = read);
            stored(state, NotifyEffect::SetRead(id, read))
        }
        NotifyMsg::MarkAll(read) => {
            state
                .chrome
                .notifications
                .iter_mut()
                .for_each(|n| n.read = read);
            stored(state, NotifyEffect::SetAllRead(read))
        }
        NotifyMsg::Delete(id) => {
            state.chrome.notifications.retain(|n| n.id != id);
            stored(state, NotifyEffect::Delete(id))
        }
        NotifyMsg::Clear => {
            state.chrome.notifications.clear();
            stored(state, NotifyEffect::Clear)
        }
        NotifyMsg::Filter(f) => {
            state.chrome.notify_filter = f;
            Vec::new()
        }
        NotifyMsg::Open(id) => open(state, id),
    }
}
