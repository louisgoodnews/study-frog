use super::*;

#[test]
pub(super) fn a_move_changes_only_the_due_date_and_can_be_undone() {
    let d = vault("move", "");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    schedule(&mut s);
    save_sm2_state(
        &s.conn,
        Uid(0xC),
        &StoredSm2 {
            state: Sm2State {
                ease: 2.5,
                repetitions: 2,
                interval_days: 6,
            },
            due: UnixMs(NOW + 5 * DAY),
            last_review: UnixMs(NOW - DAY),
        },
    )
    .unwrap();
    let before = load_mem_state(&s.conn, Uid(0xA)).unwrap().unwrap();

    let moved = move_reviews(
        &s,
        (Some(Uid(1)), &[Uid(0xA), Uid(0xC), Uid(0xE)]),
        today() + 9,
        UnixMs(NOW),
    )
    .unwrap();
    assert_eq!(moved.moved, 2, "an item with no schedule is not moved");
    assert!(moved.warning.is_none());
    let after = load_mem_state(&s.conn, Uid(0xA)).unwrap().unwrap();
    assert_eq!(after.due, local_day_start(today() + 9));
    assert_eq!(
        (after.state, after.last_review),
        (before.state, before.last_review),
        "memory untouched"
    );
    let got = plan_reviews(&s, (today(), today() + 30)).unwrap();
    assert!(
        got.iter()
            .any(|e| e.day == today() + 9 && e.items.len() == 2),
        "{got:?}"
    );

    undo_move(&s, &moved.undo).unwrap();
    assert_eq!(load_mem_state(&s.conn, Uid(0xA)).unwrap().unwrap(), before);
    assert_eq!(
        load_mem_state(&s.conn, Uid(0xC)).unwrap().unwrap().due,
        UnixMs(NOW + 5 * DAY)
    );
}

#[test]
pub(super) fn a_moved_item_is_not_due_until_its_day_and_a_move_past_the_exam_warns() {
    let d = vault("warn", "");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    schedule(&mut s);
    save_session(&mut s.conn, &exam(today() + 6)).unwrap();

    let ok = move_reviews(&s, (Some(Uid(1)), &[Uid(0xA)]), today() + 6, UnixMs(NOW)).unwrap();
    assert!(
        ok.warning.is_none(),
        "on the day of the exam is not past it"
    );
    let late = move_reviews(&s, (Some(Uid(1)), &[Uid(0xA)]), today() + 7, UnixMs(NOW)).unwrap();
    let w = late.warning.expect("a warning");
    assert!(w.contains("French") && !w.contains("Maths"), "{w}");
    let other = move_reviews(&s, (Some(Uid(2)), &[Uid(0xD)]), today() + 7, UnixMs(NOW)).unwrap();
    assert!(other.warning.is_none(), "Maths has no exam");
    let due = load_mem_state(&s.conn, Uid(0xA)).unwrap().unwrap().due;
    assert!(due.0 > NOW, "not due before its new day");
}
