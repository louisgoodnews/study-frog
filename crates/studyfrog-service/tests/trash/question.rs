use super::*;

#[test]
pub fn test_question_takes_its_unshared_related_items() {
    let question = "---\nid: 01000000000000000000000020\nkind: question\ntitle: Q\n---\nWhat is [[Shared]] and [[Own]]?\n???\nSee [[Own]].\n";
    let (d, mut s) = setup(
        "question",
        &[
            ("notes/q.md", question),
            (
                "notes/own.md",
                &note("01000000000000000000000021", "Own", "o"),
            ),
            (
                "notes/shared.md",
                &note("01000000000000000000000022", "Shared", "s"),
            ),
            (
                "notes/other.md",
                &note("01000000000000000000000023", "Other", "See [[Shared]]"),
            ),
        ],
    );
    let entry = trash_path(&mut s, "notes/q.md").unwrap();
    let originals: Vec<&str> = entry.parts.iter().map(|p| p.original.as_str()).collect();
    assert_eq!(originals, vec!["notes/q.md", "notes/own.md"]);
    assert!(d.0.join("notes/shared.md").is_file());
    restore_entry(&mut s, &entry.id).unwrap();
    assert!(d.0.join("notes/own.md").is_file());
}
