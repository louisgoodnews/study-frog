use super::*;

#[test]
pub fn test_restore_brings_back_the_content_unchanged() {
    let text = note("01000000000000000000000010", "Keep", "Body with [[Other]]");
    let (d, mut s) = setup("restore", &[("notes/keep.md", &text)]);
    let entry = trash_path(&mut s, "notes/keep.md").unwrap();
    restore_entry(&mut s, &entry.id).unwrap();
    assert_eq!(fs::read_to_string(d.0.join("notes/keep.md")).unwrap(), text);
    assert!(list_trash(&d.0).unwrap().is_empty());
}

#[test]
pub fn test_restore_folder_brings_back_every_item() {
    let (d, mut s) = setup(
        "restore_dir",
        &[
            (
                "stack/_stack.md",
                "---\nid: 01000000000000000000000011\nkind: stack\ntitle: S\n---\n",
            ),
            ("stack/a.md", &note("01000000000000000000000012", "A", "a")),
        ],
    );
    let entry = trash_path(&mut s, "stack").unwrap();
    assert!(entry.parts[0].is_folder);
    assert!(!d.0.join("stack").exists());
    restore_entry(&mut s, &entry.id).unwrap();
    assert!(d.0.join("stack/a.md").is_file());
}

#[test]
pub fn test_restore_refuses_to_overwrite() {
    let (d, mut s) = setup(
        "conflict",
        &[("notes/a.md", &note("01000000000000000000000013", "A", "x"))],
    );
    let entry = trash_path(&mut s, "notes/a.md").unwrap();
    write(&d.0, "notes/a.md", "new");
    assert!(restore_entry(&mut s, &entry.id).is_err());
    assert_eq!(fs::read_to_string(d.0.join("notes/a.md")).unwrap(), "new");
    assert_eq!(list_trash(&d.0).unwrap().len(), 1);
}
