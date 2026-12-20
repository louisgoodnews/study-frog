use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) const IDS: IdSource = IdSource {
    now_ms: 1_800_000_000_000,
    random: [7; 10],
};

pub(super) fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-track-{label}-{}", std::process::id()));
    fs::create_dir_all(dir.join("deck")).unwrap();
    let text = format!(
        "---\nid: {}\nkind: stack\ntitle: Deck\n---\n",
        format_ulid(Uid(1))
    );
    fs::write(dir.join("deck/_stack.md"), text).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

pub(super) fn item<'a>(kind: NewKind, title: &'a str, parent: Option<&'a str>) -> NewItem<'a> {
    NewItem {
        hint: "",
        answer_type: None,
        source: None,
        kind,
        title,
        text: "front",
        answer: "back",
        tags: &[],
        parent,
        priority: None,
        difficulty: None,
        also_in: None,
    }
}

pub(super) fn ids(n: u8) -> IdSource {
    IdSource {
        random: [n; 10],
        ..IDS
    }
}

#[test]
pub(super) fn a_new_card_and_a_new_stack_each_get_a_card_on_the_first_board_column() {
    let (_d, mut s) = vault("board");
    let t = create_tracked(
        &mut s,
        &item(NewKind::Card, "Bonjour", Some("deck")),
        None,
        ids(1),
    )
    .unwrap();
    assert!(t.warnings.is_empty(), "{:?}", t.warnings);
    create_tracked(&mut s, &item(NewKind::Stack, "Verbs", None), None, ids(2)).unwrap();
    let board = board_or_default(&mut s, ids(3)).unwrap();
    let titles: Vec<_> = board.columns[0]
        .cards
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(titles, ["Card: Bonjour", "Stack: Verbs"]);
    assert_eq!(
        board.columns[0].cards[0].stack,
        Some(Uid(1)),
        "linked to its stack"
    );
}

#[test]
pub(super) fn a_stack_with_a_due_date_puts_a_deadline_with_reminders_on_the_calendar() {
    let (_d, mut s) = vault("due");
    let due = DueDate {
        date: date_new(2027, 3, 1).unwrap(),
        minute: 540,
        reminders: vec![1440, 60, 60],
    };
    let t = create_tracked(
        &mut s,
        &item(NewKind::Stack, "Exam prep", None),
        Some(&due),
        ids(4),
    )
    .unwrap();
    assert!(t.warnings.is_empty(), "{:?}", t.warnings);
    let all = list_sessions(&s).unwrap();
    assert_eq!(all.len(), 1);
    let e = &all[0];
    assert_eq!(
        (e.kind, e.title.as_str(), e.reminders.clone()),
        (EventKind::Deadline, "Due: Exam prep", vec![60, 1440])
    );
    assert!(e.stack.is_some(), "linked to the stack");
}

#[test]
pub(super) fn a_non_stack_with_a_due_date_puts_a_deadline_on_the_calendar() {
    let (_d, mut s) = vault("note-due");
    let due = DueDate {
        date: date_new(2027, 3, 1).unwrap(),
        minute: 540,
        reminders: vec![0],
    };
    create_tracked(
        &mut s,
        &item(NewKind::Note, "Idea", Some("deck")),
        Some(&due),
        ids(5),
    )
    .unwrap();
    let all = list_sessions(&s).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(
        (all[0].kind, all[0].title.as_str()),
        (EventKind::Deadline, "Due: Idea")
    );
    assert_eq!(all[0].stack, Some(Uid(1)));
}
