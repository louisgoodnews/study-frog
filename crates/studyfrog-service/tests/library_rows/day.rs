use super::*;

pub(super) const DAY: i64 = 86_400_000;

pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str) -> Dir {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-librows-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("french/verbs")).unwrap();
    fs::create_dir_all(dir.join("maths")).unwrap();
    let w = |p: &str, t: &str| fs::write(dir.join(p), t).unwrap();
    w(
        "french/_stack.md",
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\nsubjects: [\"Languages, modern\"]\npriority: high\n---\n",
    );
    w(
        "french/verbs/_stack.md",
        "---\nid: 00000000000000000000000002\nkind: stack\ntitle: Verbs\n---\n",
    );
    w(
        "maths/_stack.md",
        "---\nid: 00000000000000000000000003\nkind: stack\ntitle: Mathematics\n---\n",
    );
    w(
        "french/a.md",
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Bonjour\ntags: [exam, greeting]\n---\nHello\n???\nGood morning, said the baker\n",
    );
    w(
        "french/verbs/b.md",
        "---\nid: 0000000000000000000000000B\nkind: card\ntitle: Etre\nstatus: done\ndifficulty: difficult\n---\nTo be\n???\nEtre\n",
    );
    w(
        "maths/c.md",
        "---\nid: 0000000000000000000000000C\nkind: note\ntitle: Primes\n---\nA prime has exactly two divisors.\n",
    );
    w(
        "inbox.md",
        "---\nid: 0000000000000000000000000D\nkind: question\ntitle: Loose\n---\nWhy?\n???\nBecause.\n",
    );
    w(
        "subjects.toml",
        "[[teacher]]\nname = \"Prof. Dr. Künkelmann, Harry\"\n[[subject]]\nname = \"Languages, modern\"\nteacher = \"Prof. Dr. Künkelmann, Harry\"\n",
    );
    Dir(dir)
}

pub(super) fn rows(label: &str) -> (Dir, Vec<LibraryItem>) {
    let dir = vault(label);
    let (session, _) = open_vault(dir.0.to_str().unwrap()).unwrap();
    let a = Uid(0xA);
    for (n, at) in [
        (1, NOW - 30 * DAY),
        (2, NOW - 20 * DAY),
        (3, NOW - 10 * DAY),
    ] {
        let review = Review {
            item: a,
            rating: Rating::Good,
            at: UnixMs(at),
            elapsed_days: n as f32,
        };
        insert_review_timed(&session.conn, &review, Some((1_000, 2_000))).unwrap();
    }
    let mem = StoredMem {
        state: MemState {
            stability: 12.0,
            difficulty: 5.0,
        },
        due: UnixMs(NOW + 3 * DAY),
        last_review: UnixMs(NOW - 10 * DAY),
    };
    save_mem_state(&session.conn, a, &mem).unwrap();
    let seen = ViewEvent {
        item: a,
        kind: ViewKind::View,
        at: UnixMs(NOW - DAY),
        active_ms: 5_000,
        expected_ms: None,
    };
    insert_view(&session.conn, &seen).unwrap();
    let list = load_library_rows(&session, UnixMs(NOW)).unwrap();
    (dir, list)
}

pub(super) fn titles(list: &[LibraryItem], q: &str) -> Vec<String> {
    let rows: Vec<_> = list.iter().map(|i| i.row.clone()).collect();
    run(&parse_query(q).unwrap(), &rows, NOW / DAY)
        .into_iter()
        .map(|i| rows[i].title.clone())
        .collect()
}

pub(super) fn row<'a>(list: &'a [LibraryItem], title: &str) -> &'a studyfrog_core::query_eval::Row {
    &list.iter().find(|i| i.row.title == title).unwrap().row
}
