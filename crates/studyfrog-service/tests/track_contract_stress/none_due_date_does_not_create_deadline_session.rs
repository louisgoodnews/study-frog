use super::*;

#[test]
pub(super) fn none_due_date_does_not_create_deadline_session() {
    let (_d, mut s) = vault("no-due");
    let q = item(NewKind::Question, "NoDueQuestion", Some("deck"), None);
    let t = create_tracked(&mut s, &q, None, ids(20)).unwrap();
    assert!(t.warnings.is_empty());
    assert!(list_sessions(&s).unwrap().is_empty());
}

#[test]
pub(super) fn priority_is_preserved_in_file_for_all_creatable_kinds() {
    let (d, mut s) = vault("priorities");
    let kinds = [
        (NewKind::Stack, "PStack", None, "pstack/_stack.md"),
        (NewKind::Card, "PCard", Some("deck"), "deck/pcard.md"),
        (NewKind::Note, "PNote", Some("deck"), "deck/pnote.md"),
        (NewKind::Question, "PQ", Some("deck"), "deck/pq.md"),
    ];

    for (i, (kind, title, parent, rel_path)) in kinds.iter().enumerate() {
        let new_item = item(*kind, title, *parent, Some(Priority::Highest));
        let t = create_tracked(&mut s, &new_item, None, ids((30 + i) as u8)).unwrap();
        assert!(t.warnings.is_empty());

        let raw = fs::read_to_string(d.0.join(rel_path)).unwrap();
        let doc = parse_doc(&raw).unwrap();
        assert_eq!(
            studyfrog_md::extra::extra_value(&doc, "priority").as_deref(),
            Some("highest")
        );
    }
}

#[test]
pub(super) fn excessive_reminders_exceeding_max_yields_warning_without_failing_item() {
    let (_d, mut s) = vault("excessive-reminders");
    let excessive_due = DueDate {
        date: date_new(2027, 9, 1).unwrap(),
        minute: 540,
        reminders: vec![10, 20, 30, 40, 50, 60],
    };
    let card = item(NewKind::Card, "TooManyReminders", Some("deck"), None);
    let t = create_tracked(&mut s, &card, Some(&excessive_due), ids(40)).unwrap();
    assert_eq!(t.warnings.len(), 1);
    assert!(t.warnings[0].contains("the due date was not added to the calendar"));
    assert!(list_sessions(&s).unwrap().is_empty());
}
