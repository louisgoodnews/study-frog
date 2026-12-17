use super::*;

#[test]
pub(super) fn accepted_changes_are_applied_one_by_one_and_failures_do_not_stop_the_rest() {
    let (dir, mut s) = vault("apply");
    let ids = IdSource {
        now_ms: 1_800_000_000_000,
        random: [4; 10],
    };
    let changes = vec![
        Change::CreateNote {
            stack: "a".into(),
            title: "Index".into(),
            body: "- [[T3]]".into(),
        },
        Change::CreateCard {
            stack: "a".into(),
            front: "Capital of Peru?".into(),
            back: "Lima".into(),
            source: None,
        },
        Change::CreateQuestion {
            stack: "z".into(),
            prompt: "Why?".into(),
            reference: "Because".into(),
            source: None,
        },
        Change::UpdateItem {
            uid: format_ulid(Uid(2)),
            fields: vec![("body".into(), "New body".into())],
        },
        Change::UpdateItem {
            uid: format_ulid(Uid(3)),
            fields: vec![("body".into(), "nope".into())],
        },
        Change::UpdateItem {
            uid: "NOT-AN-ID".into(),
            fields: vec![("body".into(), "x".into())],
        },
    ];
    let done = apply_changes(&mut s, &changes, ids, UnixMs(1_800_000_000_000));
    assert_eq!(
        (done.created, done.updated, done.failed.len()),
        (3, 1, 2),
        "{:?}",
        done.failed
    );
    assert!(
        fs::read_to_string(dir.join("a/n.md"))
            .unwrap()
            .contains("New body")
    );
    assert!(
        dir.join("a/index.md").is_file()
            && fs::read_to_string(dir.join("a/capital-of-peru.md"))
                .unwrap()
                .contains("Lima")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
pub(super) fn an_exam_covers_cards_and_questions_and_its_verdicts_become_reviews() {
    let (dir, mut s) = vault("exam");
    let items = exam_items(&s, &["a".to_owned()], 10).unwrap();
    assert_eq!(
        items.iter().map(|i| i.prompt.as_str()).collect::<Vec<_>>(),
        ["front?", "Prompt?"],
        "notes are not examined"
    );
    assert_eq!(exam_items(&s, &["a".to_owned()], 1).unwrap().len(), 1);
    let results = vec![
        ExamResult {
            uid: format_ulid(Uid(3)),
            verdict: Verdict::Correct,
        },
        ExamResult {
            uid: format_ulid(Uid(4)),
            verdict: Verdict::Incorrect,
        },
    ];
    assert_eq!(
        record_exam(&mut s, &results, UnixMs(1_800_000_000_000)).unwrap(),
        2
    );
    let rows = studyfrog_store::reports::load_review_history(&s.conn).unwrap();
    let ratings: Vec<u8> = rows
        .iter()
        .map(|r| studyfrog_core::review::rating_value(r.rating))
        .collect();
    assert_eq!(ratings, [3, 1], "correct is Good, incorrect is Again");
    let _ = fs::remove_dir_all(&dir);
}
