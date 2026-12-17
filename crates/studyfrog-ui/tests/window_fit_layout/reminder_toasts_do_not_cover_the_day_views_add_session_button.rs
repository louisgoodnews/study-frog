use super::*;

#[test]
pub(super) fn reminder_toasts_do_not_cover_the_day_views_add_session_button() {
    let mut m = open_model();
    m.state.screen = Screen::Calendar;
    m.state.planner.loaded = true;
    m.state.planner.view_mode = CalendarViewMode::Day;
    m.state.planner.selected = date_new(2026, 11, 23).unwrap();
    for title in ["Essay 2", "Kurzquiz"] {
        m.state.toasts.push(Toast {
            title: "Homework due".into(),
            detail: format!("{title} (due in 1 h 8 min, 2026-11-23 22:30)"),
            action: ToastAction::OpenCalendar,
            expires_ms: None,
        });
    }
    let (w, h) = (1280.0, 800.0);
    let harness = build(m, w, h);
    let add = harness.get_by_label("+ Add session").rect();
    let toasts = harness.query_all_by_label_contains("(due in ").count();
    assert_eq!(toasts, 2, "both reminder toasts are shown");
    for toast in harness.query_all_by_label_contains("(due in ") {
        let r = toast.rect();
        assert!(
            !r.intersects(add),
            "a toast {r:?} covers + Add session {add:?}"
        );
        assert!(
            r.max.y <= h && r.min.x >= 0.0,
            "a toast runs off the window"
        );
    }
}
