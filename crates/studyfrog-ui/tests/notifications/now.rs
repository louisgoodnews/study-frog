use super::*;

pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) const HOUR: i64 = 3_600_000;

pub(super) fn notice(id: u64, at_ms: i64, kind: NoticeKind) -> Notification {
    Notification {
        id,
        kind,
        text: format!("n{id}"),
        at_ms,
        read: false,
        target: None,
    }
}

/// A model whose vault's stored list has been read (so changes are stored too).
pub(super) fn loaded() -> Model {
    let mut m = open_model();
    m.state.wall_ms = NOW;
    apply(
        &mut m,
        Msg::Chrome(ChromeMsg::NotificationsLoaded(Ok(Vec::new()))),
    );
    m
}

/// Raise a notification through the status-line notice, the way the app does.
pub(super) fn raise(m: &mut Model, text: &str) -> Vec<Effect> {
    apply(m, Msg::Chrome(ChromeMsg::SearchEdited("q".into())));
    apply(
        m,
        Msg::Chrome(ChromeMsg::SearchResults("q".into(), Err(text.into()))),
    )
}

pub(super) fn adds(fx: &[Effect]) -> Vec<&Notification> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::Notifications(NotifyEffect::Add(n)) => Some(n),
            _ => None,
        })
        .collect()
}

pub(super) fn mine(m: &mut Model, msg: NotifyMsg) -> Vec<Effect> {
    apply(m, Msg::Chrome(ChromeMsg::Notify(msg)))
}

#[test]
pub(super) fn a_notice_becomes_a_stored_notification_with_an_id_a_time_and_an_unread_flag() {
    let mut m = loaded();
    let fx = raise(&mut m, "disk");
    let added = adds(&fx);
    assert_eq!(added.len(), 1);
    let n = added[0];
    assert_eq!(
        (n.text.as_str(), n.at_ms, n.read, n.kind),
        ("Search failed: disk", NOW, false, NoticeKind::Error)
    );
    raise(&mut m, "again");
    let ids: Vec<u64> = m.state.chrome.notifications.iter().map(|n| n.id).collect();
    assert_eq!(ids.len(), 2);
    assert!(ids[0] < ids[1], "ids rise: {ids:?}");
    assert_eq!(unread(&m.state.chrome), 2);
    let fx = raise(&mut m, "again");
    assert!(
        adds(&fx).is_empty() && m.state.chrome.notifications.len() == 2,
        "an unchanged notice is not added again"
    );
}

#[test]
pub(super) fn nothing_is_stored_before_the_stored_list_is_read_and_what_came_first_is_merged_then()
{
    let mut m = open_model();
    m.state.wall_ms = NOW;
    let fx = raise(&mut m, "early");
    assert!(
        adds(&fx).is_empty(),
        "the list of the vault has not arrived"
    );
    let stored = vec![
        notice(5, NOW - 3 * HOUR, NoticeKind::Info),
        notice(9, NOW - HOUR, NoticeKind::Error),
    ];
    let fx = apply(
        &mut m,
        Msg::Chrome(ChromeMsg::NotificationsLoaded(Ok(stored))),
    );
    let list = &m.state.chrome.notifications;
    assert_eq!(
        list.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
        ["n5", "n9", "Search failed: early"]
    );
    let early = list.last().unwrap();
    assert_eq!(early.id, 10, "renumbered after the stored ones");
    assert_eq!(adds(&fx).len(), 1, "and stored now");
    assert!(fx.contains(&Effect::Notifications(NotifyEffect::Prune)));
    let more = raise(&mut m, "later");
    assert_eq!(adds(&more).len(), 1, "from here on everything is stored");
}

#[test]
pub(super) fn notifications_older_than_thirty_days_are_dropped_when_the_list_is_read() {
    let mut m = open_model();
    m.state.wall_ms = NOW;
    let stored = vec![
        notice(1, NOW - MAX_AGE_MS - 1, NoticeKind::Info),
        notice(2, NOW - MAX_AGE_MS + HOUR, NoticeKind::Info),
    ];
    apply(
        &mut m,
        Msg::Chrome(ChromeMsg::NotificationsLoaded(Ok(stored))),
    );
    assert_eq!(m.state.chrome.notifications.len(), 1);
    assert_eq!(m.state.chrome.notifications[0].id, 2);
}
