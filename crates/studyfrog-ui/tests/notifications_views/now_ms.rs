use super::*;

pub(super) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

pub(super) fn n(id: u64, text: &str, kind: NoticeKind, read: bool, age_ms: i64) -> Notification {
    Notification {
        id,
        kind,
        text: text.into(),
        at_ms: now_ms() - age_ms,
        read,
        target: None,
    }
}

pub(super) fn model(list: Vec<Notification>) -> Model {
    let mut m = open_model();
    m.state.wall_ms = now_ms();
    apply(
        &mut m,
        Msg::Chrome(ChromeMsg::NotificationsLoaded(Ok(list))),
    );
    apply(
        &mut m,
        Msg::Chrome(ChromeMsg::ToggleMenu(Menu::Notifications)),
    );
    m
}

pub(super) fn three() -> Vec<Notification> {
    vec![
        n(1, "Saved.", NoticeKind::Info, true, 5_000),
        n(
            2,
            "Could not save the subjects: disk full",
            NoticeKind::Error,
            false,
            4_000,
        ),
        n(3, "Created \"Einführung\".", NoticeKind::Info, false, 3_000),
    ]
}

#[test]
pub(super) fn the_panel_lists_everything_under_today_with_the_unread_count() {
    let mut h = harness(model(three()));
    h.run_steps(2);
    assert!(h.query_by_label("Notifications (2 unread)").is_some());
    assert!(h.query_by_label("Today").is_some());
    for text in [
        "Saved.",
        "Could not save the subjects: disk full",
        "Created \"Einführung\".",
    ] {
        assert!(h.query_by_label(text).is_some(), "{text}");
    }
    assert_all_named(&h, "notification panel");
}

#[test]
pub(super) fn mark_read_and_mark_unread_and_delete_act_on_one_notification() {
    let mut h = harness(model(three()));
    h.run_steps(2);
    h.get_by_label("Mark read: Created \"Einführung\".").click();
    h.run_steps(2);
    assert_eq!(unread(&h.state().0.state.chrome), 1);
    h.get_by_label("Mark unread: Saved.").click();
    h.run_steps(2);
    assert_eq!(unread(&h.state().0.state.chrome), 2);
    h.get_by_label("Delete: Saved.").click();
    h.run_steps(2);
    assert_eq!(h.state().0.state.chrome.notifications.len(), 2);
    assert!(h.query_by_label("Saved.").is_none());
}

#[test]
pub(super) fn mark_all_read_and_clear_all_work_from_the_header() {
    let mut h = harness(model(three()));
    h.run_steps(2);
    h.get_by_label("Mark all read").click();
    h.run_steps(2);
    assert_eq!(unread(&h.state().0.state.chrome), 0);
    assert!(h.query_by_label("Notifications (0 unread)").is_some());
    h.get_by_label("Clear all").click();
    h.run_steps(2);
    assert!(h.state().0.state.chrome.notifications.is_empty());
    assert!(h.query_by_label("Nothing yet.").is_some());
}

#[test]
pub(super) fn the_filters_show_unread_or_errors_and_say_when_nothing_matches() {
    let mut h = harness(model(three()));
    h.run_steps(2);
    h.get_by_label("Show: Errors").click();
    h.run_steps(2);
    assert!(
        h.query_by_label("Could not save the subjects: disk full")
            .is_some()
    );
    assert!(h.query_by_label("Saved.").is_none());
    h.get_by_label("Show: Unread").click();
    h.run_steps(2);
    assert!(
        h.query_by_label("Saved.").is_none()
            && h.query_by_label("Created \"Einführung\".").is_some()
    );
    assert_eq!(h.state().0.state.chrome.notify_filter, NotifyFilter::Unread);

    let mut quiet = harness(model(vec![n(1, "Saved.", NoticeKind::Info, true, 1_000)]));
    quiet.run_steps(2);
    quiet.get_by_label("Show: Errors").click();
    quiet.run_steps(2);
    assert!(quiet.query_by_label("No errors.").is_some());
    quiet.get_by_label("Show: Unread").click();
    quiet.run_steps(2);
    assert!(quiet.query_by_label("Everything is read.").is_some());
}
