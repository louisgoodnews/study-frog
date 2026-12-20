use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) const IDS: IdSource = IdSource {
    now_ms: 1_800_000_000_000,
    random: [42; 10],
};

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-track-stress-{label}-{}",
        std::process::id()
    ));
    fs::create_dir_all(dir.join("deck")).unwrap();
    let text = format!(
        "---\nid: {}\nkind: stack\ntitle: Deck\n---\n",
        format_ulid(Uid(1))
    );
    fs::write(dir.join("deck/_stack.md"), text).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn item<'a>(
    kind: NewKind,
    title: &'a str,
    parent: Option<&'a str>,
    priority: Option<Priority>,
) -> NewItem<'a> {
    NewItem {
        hint: "",
        answer_type: None,
        source: None,
        kind,
        title,
        text: "Front or description body text",
        answer: "Back or reference answer",
        tags: &[],
        parent,
        priority,
        difficulty: None,
        also_in: None,
    }
}

pub(super) fn ids(n: u8) -> IdSource {
    let mut r = [n; 10];
    r[0] = n;
    IdSource { random: r, ..IDS }
}

#[test]
pub(super) fn all_four_kinds_with_due_dates_create_deadline_sessions_and_link_stacks() {
    let (_d, mut s) = vault("all-kinds");
    let test_date = date_new(2027, 5, 20).unwrap();
    let cases = [
        (NewKind::Stack, "SubStack", None, "Due: SubStack"),
        (NewKind::Card, "CardTitle", Some("deck"), "Due: CardTitle"),
        (NewKind::Note, "NoteTitle", Some("deck"), "Due: NoteTitle"),
        (NewKind::Question, "QTitle", Some("deck"), "Due: QTitle"),
    ];

    for (i, (kind, title, parent, expected_due_title)) in cases.iter().enumerate() {
        let due = DueDate {
            date: test_date,
            minute: 600 + (i as u16 * 30),
            reminders: vec![1440, 60, 15],
        };
        let new_item = item(*kind, title, *parent, Some(Priority::High));
        let t = create_tracked(&mut s, &new_item, Some(&due), ids((i + 1) as u8)).unwrap();
        assert!(t.warnings.is_empty(), "{:?}", t.warnings);

        let sessions = list_sessions(&s).unwrap();
        let session = sessions
            .iter()
            .find(|sess| sess.title == *expected_due_title)
            .unwrap();
        assert_eq!(session.kind, EventKind::Deadline);
        assert_eq!(session.start.date, test_date);
        assert_eq!(session.start.minute, due.minute);
        assert_eq!(session.duration_min, 15);
        assert_eq!(session.repeat, Repeat::Never);
        assert_eq!(session.ends, Ends::Forever);
        assert_eq!(session.reminders, vec![15, 60, 1440]);
        assert!(session.stack.is_some());
        if *parent == Some("deck") {
            assert_eq!(session.stack, Some(Uid(1)));
        }
    }
}

#[test]
pub(super) fn reminder_deduplication_sorting_and_empty_list_handling() {
    let (_d, mut s) = vault("reminders-stress");
    let test_date = date_new(2027, 8, 15).unwrap();

    let due_dups = DueDate {
        date: test_date,
        minute: 540,
        reminders: vec![1440, 0, 60, 1440, 0, 30],
    };
    let card = item(NewKind::Card, "DupsCard", Some("deck"), None);
    let t1 = create_tracked(&mut s, &card, Some(&due_dups), ids(10)).unwrap();
    assert!(t1.warnings.is_empty(), "{:?}", t1.warnings);

    let s1 = list_sessions(&s)
        .unwrap()
        .into_iter()
        .find(|x| x.title == "Due: DupsCard")
        .unwrap();
    assert_eq!(s1.reminders, vec![0, 30, 60, 1440]);

    let due_empty = DueDate {
        date: test_date,
        minute: 540,
        reminders: vec![],
    };
    let note = item(NewKind::Note, "EmptyRemindersNote", Some("deck"), None);
    let t2 = create_tracked(&mut s, &note, Some(&due_empty), ids(11)).unwrap();
    assert!(t2.warnings.is_empty(), "{:?}", t2.warnings);

    let s2 = list_sessions(&s)
        .unwrap()
        .into_iter()
        .find(|x| x.title == "Due: EmptyRemindersNote")
        .unwrap();
    assert!(s2.reminders.is_empty());
}
