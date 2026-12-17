use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) const DAY: i64 = 86_400_000;

pub(super) const NOON: i64 = 1_800_000_000_000 - (1_800_000_000_000 % DAY) + 12 * 3_600_000;

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-home-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("deck")).unwrap();
    let id = |n: u128| format_ulid(Uid(n));
    fs::write(
        dir.join("deck/_stack.md"),
        format!("---\nid: {}\nkind: stack\ntitle: Deck\n---\n", id(1)),
    )
    .unwrap();
    for n in [10, 11, 12] {
        let text = format!(
            "---\nid: {}\nkind: card\ntitle: C{n}\n---\nq\n???\na\n",
            id(n)
        );
        fs::write(dir.join(format!("deck/c{n}.md")), text).unwrap();
    }
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn review(s: &VaultSession, item: u128, at: i64) {
    let (r, mem) = apply_rating(None, Uid(item), Rating::Good, UnixMs(at), &params_default());
    insert_review(&s.conn, &r).unwrap();
    save_mem_state(&s.conn, Uid(item), &mem).unwrap();
}

#[test]
pub(super) fn the_summary_counts_due_and_new_items_per_stack_and_what_is_ready_today() {
    let (_d, s) = vault("counts");
    review(&s, 10, NOON - 30 * DAY); // long overdue
    review(&s, 11, NOON - 100); // reviewed a moment ago: not due
    let now = UnixMs(NOON);
    let h = home_summary(&s, now, 0, day_from(UnixMs(NOON - 12 * 3_600_000))).unwrap();
    assert_eq!(
        (h.due_now, h.new_items),
        (1, 1),
        "C10 is due, C12 was never reviewed"
    );
    assert_eq!(h.stacks.len(), 1);
    assert_eq!(
        (h.stacks[0].title.as_str(), h.stacks[0].due, h.stacks[0].new),
        ("Deck", 1, 1)
    );
    assert_eq!(h.ready_today, 2, "the due item plus the new one");
    assert_eq!(h.hour, 12);
    assert_eq!(h.recent_items.len(), 3);
}

#[test]
pub(super) fn reviews_today_the_streak_and_recent_runs_are_reported() {
    let (_d, s) = vault("activity");
    for (item, ago) in [(10, 2 * DAY), (11, DAY), (12, 3_600_000)] {
        review(&s, item, NOON - ago);
    }
    s.conn
        .execute(
            "INSERT INTO run (uid, mode, state, started_at_ms) VALUES (?1, 'flip', 'finished', ?2)",
            rusqlite::params![format_ulid(Uid(500)), NOON - 7_200_000],
        )
        .unwrap();
    for (seq, kind) in [(0, "item_rated"), (1, "item_rated"), (2, "item_skipped")] {
        s.conn.execute("INSERT INTO run_event (run_uid, seq, t_ms, item_uid, kind, payload) VALUES (?1, ?2, 0, NULL, ?3, NULL)", rusqlite::params![format_ulid(Uid(500)), seq, kind]).unwrap();
    }
    let day = day_from(UnixMs(NOON - 12 * 3_600_000));
    let h = home_summary(&s, UnixMs(NOON), 0, day).unwrap();
    assert_eq!(h.reviews_today, 1, "only the review an hour ago is today");
    assert_eq!(h.streak_days, 3, "two days ago, yesterday and today");
    assert_eq!(h.recent_runs.len(), 1);
    let run = &h.recent_runs[0];
    assert_eq!(
        (run.rated, run.skipped, run.state.as_str()),
        (2, 1, "finished")
    );
}

#[test]
pub(super) fn todays_sessions_are_listed_with_their_stack_in_time_order() {
    let (_d, mut s) = vault("sessions");
    let today = utc_to_local(UnixMs(NOON), 0).date;
    let make = |id: u128, title: &str, minute: u16, stack: Option<Uid>| Session {
        id: Uid(id),
        title: title.into(),
        stack,
        start: LocalTime {
            date: today,
            minute,
        },
        duration_min: 30,
        repeat: Repeat::Never,
        ends: Ends::Forever,
        cancelled: Vec::new(),
        notes: String::new(),
        kind: Default::default(),
        reminders: Vec::new(),
    };
    save_session_checked(&mut s, make(1, "Evening", 19 * 60, None)).unwrap();
    save_session_checked(&mut s, make(2, "Morning drills", 8 * 60 + 30, Some(Uid(1)))).unwrap();
    let h = home_summary(&s, UnixMs(NOON), 0, day_from(UnixMs(NOON - 12 * 3_600_000))).unwrap();
    let list: Vec<(&str, u16, Option<&str>)> = h
        .sessions_today
        .iter()
        .map(|t| (t.title.as_str(), t.start_minute, t.stack.as_deref()))
        .collect();
    assert_eq!(
        list,
        [
            ("Morning drills", 510, Some("Deck")),
            ("Evening", 1140, None)
        ]
    );
}
