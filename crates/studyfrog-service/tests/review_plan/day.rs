use super::*;

pub(super) const DAY: i64 = 86_400_000;

pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str, stack_extra: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-rplan-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("french")).unwrap();
    fs::create_dir_all(dir.join("maths")).unwrap();
    let w = |p: &str, t: String| fs::write(dir.join(p), t).unwrap();
    w(
        "french/_stack.md",
        format!(
            "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n{stack_extra}---\n"
        ),
    );
    w(
        "maths/_stack.md",
        "---\nid: 00000000000000000000000002\nkind: stack\ntitle: Maths\n---\n".into(),
    );
    for (id, folder, name, extra) in [
        ('A', "french", "a", ""),
        ('B', "french", "b", "status: done\n"),
        ('C', "french", "c", ""),
        ('D', "maths", "d", ""),
    ] {
        w(
            &format!("{folder}/{name}.md"),
            format!(
                "---\nid: 0000000000000000000000000{id}\nkind: card\ntitle: Item {name}\n{extra}---\nQ\n???\nA\n"
            ),
        );
    }
    Dir(dir)
}

pub(super) fn fsrs(due: i64) -> StoredMem {
    StoredMem {
        state: MemState {
            stability: 12.0,
            difficulty: 5.0,
        },
        due: UnixMs(due),
        last_review: UnixMs(NOW - 5 * DAY),
    }
}

pub(super) fn today() -> i64 {
    local_day_of(UnixMs(NOW))
}

pub(super) fn exam(day: i64) -> Session {
    Session {
        id: Uid(900),
        title: "French exam".into(),
        stack: Some(Uid(1)),
        start: LocalTime {
            date: date_from_days(day),
            minute: 540,
        },
        duration_min: 60,
        repeat: Repeat::Never,
        ends: Ends::Forever,
        cancelled: Vec::new(),
        notes: String::new(),
        kind: EventKind::Exam,
        reminders: Vec::new(),
    }
}

pub(super) fn schedule(s: &mut studyfrog_service::session::VaultSession) {
    for (id, days) in [(0xA, 3), (0xB, 3), (0xC, 5), (0xD, 3)] {
        save_mem_state(&s.conn, Uid(id), &fsrs(NOW + days * DAY)).unwrap();
    }
}

#[test]
pub(super) fn entries_group_by_stack_and_day_and_skip_done_items_and_paused_stacks() {
    let d = vault("group", "");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    schedule(&mut s);
    let got = plan_reviews(&s, (today(), today() + 30)).unwrap();
    let shape: Vec<_> = got
        .iter()
        .map(|e| {
            (
                e.day - today(),
                e.stack.map(|u| u.0),
                e.items.len(),
                e.stack_size,
            )
        })
        .collect();
    assert_eq!(
        shape,
        [(3, Some(1), 1, 3), (3, Some(2), 1, 1), (5, Some(1), 1, 3)],
        "b is done and so left out"
    );

    let d = vault("paused", "status: paused\n");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    schedule(&mut s);
    let got = plan_reviews(&s, (today(), today() + 30)).unwrap();
    assert!(
        got.iter().all(|e| e.stack == Some(Uid(2))),
        "a paused stack plans nothing: {got:?}"
    );
}
