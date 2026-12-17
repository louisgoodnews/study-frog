use super::*;

pub(super) fn session(id: u128, title: &str, repeat: Repeat) -> Session {
    Session {
        id: Uid(id),
        title: title.into(),
        stack: Some(Uid(1)),
        start: LocalTime {
            date: date_new(2026, 10, 12).unwrap(),
            minute: 9 * 60,
        },
        duration_min: 30,
        repeat,
        ends: Ends::Forever,
        cancelled: Vec::new(),
        notes: String::new(),
        kind: Default::default(),
        reminders: Vec::new(),
    }
}

pub(super) fn calendar_model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Calendar;
    let today = date_new(2026, 10, 12).unwrap();
    let sessions = vec![session(
        7,
        "French drills",
        Repeat::Weekly { every: 1, days: 0 },
    )];
    apply(&mut m, Msg::Plan(PlanMsg::Loaded(Ok((sessions, today)))));
    m
}

pub(super) fn board_model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Board;
    let ids = [Uid(21), Uid(22), Uid(23), Uid(24)];
    let mut b = board_default(ids);
    for (i, t) in ["Read", "Write", "Review notes"].into_iter().enumerate() {
        b = add_card(
            &b,
            ids[i.min(1)],
            card_new(Uid(100 + i as u128), t),
            MoveMode::Force,
        )
        .unwrap();
    }
    apply(&mut m, Msg::Board(BoardMsg::Loaded(Ok(b))));
    m
}

#[test]
pub(super) fn the_month_grid_marks_days_with_sessions_including_repeats() {
    let mut h = harness(calendar_model());
    h.run();
    assert!(h.query_by_label("October 2026").is_some());
    assert!(h.query_by_label("12 · 1").is_some(), "the first occurrence");
    assert!(h.query_by_label("19 · 1").is_some(), "the weekly repeat");
    assert!(
        h.query_by_label("13").is_some(),
        "a day without sessions has no count"
    );
    assert!(h.query_by_label("Sessions on 2026-10-12").is_some());
    assert!(h.query_by_label("Edit French drills").is_some());
}

#[test]
pub(super) fn month_buttons_and_day_selection_drive_the_state() {
    let mut h = harness(calendar_model());
    h.run();
    h.get_by_label("Next month").click();
    h.run();
    assert_eq!(h.state().0.state.planner.month, (2026, 11));
    h.get_by_label("Today").click();
    h.run();
    assert_eq!(h.state().0.state.planner.month, (2026, 10));
    h.get_by_label("19 · 1").click();
    h.run();
    assert!(h.query_by_label("Sessions on 2026-10-19").is_some());
}

#[test]
pub(super) fn the_day_panel_offers_edit_delete_skip_and_rehearse() {
    let mut h = harness(calendar_model());
    h.run();
    h.get_by_label("Skip French drills today").click();
    h.run();
    assert!(
        h.state()
            .1
            .contains(&Effect::Planner(EffectPlanner::CancelOccurrence(
                Uid(7),
                date_new(2026, 10, 12).unwrap()
            )))
    );
    h.get_by_label("Delete French drills").click();
    h.run();
    assert!(
        h.state()
            .1
            .contains(&Effect::Planner(EffectPlanner::DeleteSession(Uid(7))))
    );
    h.get_by_label("Start rehearsal for French drills").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Rehearse);
}

#[test]
pub(super) fn the_session_form_sends_a_session_to_be_saved() {
    let mut h = harness(calendar_model());
    h.run();
    h.get_by_label("Add to calendar").click();
    h.run();
    h.get_by_label("Title").focus();
    h.get_by_label("Title").type_text("Maths");
    h.run();
    h.get_by_label("Weekly").click();
    h.run();
    assert!(h.query_by_label("Repeat every (interval)").is_some());
    h.get_by_label("Save entry").click();
    h.run();
    let saved = h.state().1.iter().find_map(|e| match e {
        Effect::Planner(EffectPlanner::SaveSession(s)) => Some(s.clone()),
        _ => None,
    });
    let s = saved.expect("a SaveSession effect");
    assert_eq!((s.title.as_str(), s.id), ("Maths", Uid(0)));
    assert!(matches!(s.repeat, Repeat::Weekly { every: 1, .. }));
}
