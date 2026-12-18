use super::*;

/// How many are not yet read.
pub fn unread_count(list: &[Notification]) -> usize {
    list.iter().filter(|n| !n.read).count()
}

/// The notifications the filter lists, newest first.
pub fn visible(list: &[Notification], filter: NotifyFilter) -> Vec<&Notification> {
    let mut shown: Vec<&Notification> = list
        .iter()
        .filter(|n| match filter {
            NotifyFilter::All => true,
            NotifyFilter::Unread => !n.read,
            NotifyFilter::Errors => n.kind == NoticeKind::Error,
        })
        .collect();
    shown.sort_by(|a, b| b.at_ms.cmp(&a.at_ms).then(b.id.cmp(&a.id)));
    shown
}

/// Returns the local calendar date of a millisecond timestamp at the given UTC offset.
pub(in super::super) fn local_date(at_ms: i64, offset_minutes: i32) -> Date {
    utc_to_local(UnixMs(at_ms), offset_minutes).date
}

/// The notifications under "Today", "Yesterday" or their date, newest group first; `shown` is newest first.
pub fn by_day<'a>(
    shown: &[&'a Notification],
    now_ms: i64,
    offset_minutes: i32,
) -> Vec<(String, Vec<&'a Notification>)> {
    let today = local_date(now_ms, offset_minutes);
    let mut groups: Vec<(Date, Vec<&Notification>)> = Vec::new();
    for n in shown {
        let day = local_date(n.at_ms, offset_minutes);
        match groups.last_mut().filter(|(d, _)| *d == day) {
            Some((_, list)) => list.push(n),
            None => groups.push((day, vec![n])),
        }
    }
    groups
        .into_iter()
        .map(|(d, list)| {
            let label = match days_between(d, today) {
                0 => "Today".to_owned(),
                1 => "Yesterday".to_owned(),
                _ => format_date(d),
            };
            (label, list)
        })
        .collect()
}

/// Tells whether notifications are saved to the vault, which needs an open vault and loaded notifications.
pub(in super::super) fn persisting(state: &State) -> bool {
    state.chrome.notify_vault.is_some() && state.chrome.notify_loaded
}

/// Raise a notification. It is stored when the vault's list has been read.
pub fn push(
    state: State,
    notice: (NoticeKind, String),
    target: Option<NotifyTarget>,
) -> (State, Vec<Effect>) {
    let mut state = state;
    let effects = push_in_place(&mut state, notice, target);
    (state, effects)
}

/// Adds a notice to the list of the state in place, and returns the effects that store it.
pub fn push_in_place(
    state: &mut State,
    (kind, text): (NoticeKind, String),
    target: Option<NotifyTarget>,
) -> Vec<Effect> {
    let saving = persisting(state);
    let id = state.chrome.next_id.max(1);
    let n = Notification {
        id,
        kind,
        text,
        at_ms: state.wall_ms,
        read: false,
        target,
    };
    state.chrome.next_id = id + 1;
    let mut effects = Vec::new();
    if saving {
        effects.push(Effect::Notifications(NotifyEffect::Add(n.clone())));
    }
    state.chrome.notifications.push(n);
    if state.chrome.notifications.len() > MAX_NOTIFICATIONS {
        state.chrome.notifications.remove(0);
        if saving {
            effects.push(Effect::Notifications(NotifyEffect::Prune));
        }
    }
    effects
}

/// The effect that writes a notice raised since `before` to the application log, if there is one.
/// The window calls it around each step, so that the update itself stays free of it.
pub fn log_new(before: &Option<Notice>, state: &State) -> Option<Effect> {
    let n = state
        .notice
        .as_ref()
        .filter(|n| Some(*n) != before.as_ref())?;
    Some(Effect::Notifications(NotifyEffect::Log(
        n.kind,
        n.text.clone(),
        state.wall_ms,
    )))
}
