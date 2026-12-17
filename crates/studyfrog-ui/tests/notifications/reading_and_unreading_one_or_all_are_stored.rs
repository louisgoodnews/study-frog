use super::*;

#[test]
pub(super) fn reading_and_unreading_one_or_all_are_stored() {
    let mut m = loaded();
    raise(&mut m, "a");
    raise(&mut m, "b");
    let (a, b) = (
        m.state.chrome.notifications[0].id,
        m.state.chrome.notifications[1].id,
    );
    let fx = mine(&mut m, NotifyMsg::MarkRead(a, true));
    assert_eq!(fx, [Effect::Notifications(NotifyEffect::SetRead(a, true))]);
    assert_eq!(unread(&m.state.chrome), 1);
    mine(&mut m, NotifyMsg::MarkRead(a, false));
    assert_eq!(unread(&m.state.chrome), 2);
    let fx = mine(&mut m, NotifyMsg::MarkAll(true));
    assert_eq!(fx, [Effect::Notifications(NotifyEffect::SetAllRead(true))]);
    assert_eq!(unread(&m.state.chrome), 0);
    mine(&mut m, NotifyMsg::MarkAll(false));
    assert_eq!(unread(&m.state.chrome), 2);
    assert!(m.state.chrome.notifications.iter().any(|n| n.id == b));
}

#[test]
pub(super) fn deleting_one_and_clearing_all_are_stored() {
    let mut m = loaded();
    raise(&mut m, "a");
    raise(&mut m, "b");
    let first = m.state.chrome.notifications[0].id;
    let fx = mine(&mut m, NotifyMsg::Delete(first));
    assert_eq!(fx, [Effect::Notifications(NotifyEffect::Delete(first))]);
    assert_eq!(m.state.chrome.notifications.len(), 1);
    let fx = mine(&mut m, NotifyMsg::Clear);
    assert_eq!(fx, [Effect::Notifications(NotifyEffect::Clear)]);
    assert!(m.state.chrome.notifications.is_empty());
}

#[test]
pub(super) fn the_list_is_capped_and_the_database_is_told_to_prune() {
    let mut m = loaded();
    let mut pruned = false;
    for i in 0..MAX_NOTIFICATIONS + 3 {
        let fx = raise(&mut m, &format!("m{i}"));
        pruned |= fx.contains(&Effect::Notifications(NotifyEffect::Prune));
    }
    assert_eq!(m.state.chrome.notifications.len(), MAX_NOTIFICATIONS);
    assert!(pruned);
    assert_eq!(m.state.chrome.notifications[0].text, "Search failed: m3");
}
