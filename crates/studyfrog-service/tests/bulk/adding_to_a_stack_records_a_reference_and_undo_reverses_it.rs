use super::*;

#[test]
pub(super) fn adding_to_a_stack_records_a_reference_and_undo_reverses_it() {
    let d = vault("add-to");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let done = bulk_apply(&mut s, &[Uid(10)], &BulkEdit::AddTo("b".into()), NOW).unwrap();
    assert_eq!(done.changed, 1);
    let text = read(&d, "a/one.md");
    assert!(text.contains("referenced_by: ["), "{text}");
    assert!(text.contains(&ulid(2)));

    // Undo restores the original file
    bulk_undo(&mut s, &done.undo).unwrap();
    let text_after = read(&d, "a/one.md");
    assert!(!text_after.contains("referenced_by"), "{text_after}");
}

#[test]
pub(super) fn saved_filters_are_kept_in_the_vault_and_replaced_by_name() {
    let d = vault("filters");
    let (s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    assert!(load_filters(&s).0.is_empty());
    let f = |n: &str, q: &str| SavedFilter {
        name: n.into(),
        query: q.into(),
    };
    save_filter(&s, f("Due", "due <= 7d")).unwrap();
    save_filter(&s, f("Cards", "type = card")).unwrap();
    let list = save_filter(&s, f("due", "due <= 3d")).unwrap();
    assert_eq!(list, [f("due", "due <= 3d"), f("Cards", "type = card")]);
    assert_eq!(load_filters(&s).0, list);
    assert!(read(&d, "filters.toml").contains("[[filter]]"));
    assert_eq!(delete_filter(&s, "CARDS").unwrap(), [f("due", "due <= 3d")]);
    assert!(save_filter(&s, f(" ", "x")).is_err());
    fs::write(d.0.join("filters.toml"), "nonsense = [").unwrap();
    let (list, why) = load_filters(&s);
    assert!(list.is_empty() && why.unwrap().contains("filters.toml is not used"));
    assert!(
        save_filter(&s, f("A", "b")).is_err(),
        "a broken file is not overwritten"
    );
}
