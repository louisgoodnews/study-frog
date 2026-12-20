use super::*;

#[test]
pub(super) fn items_go_into_a_stack_with_tags_and_count_for_the_nearest_stack() {
    let (d, mut s) = vault("items");
    make(&mut s, 1, item(NewKind::Stack, "French", "", "", None)).unwrap();
    make(
        &mut s,
        2,
        item(NewKind::Stack, "Verbs", "", "", Some("french")),
    )
    .unwrap();
    let tags = vec!["geo".to_owned(), "easy".to_owned()];
    let card = NewItem {
        hint: "",
        answer_type: None,
        source: None,
        tags: &tags,
        ..item(NewKind::Card, "", "Bonjour?", "Hello", Some("french/verbs"))
    };
    let (info, c) = create_item(&mut s, &card, ids(3)).unwrap();
    assert_eq!(
        (c.title.as_str(), c.path.as_str()),
        ("Bonjour?", "french/verbs/bonjour.md")
    );
    let (info2, _) = create_item(
        &mut s,
        &item(NewKind::Note, "Pronouns", "je, tu, il", "", Some("french")),
        ids(4),
    )
    .unwrap();
    let (info3, _) = create_item(
        &mut s,
        &item(
            NewKind::Question,
            "",
            "Capital of France?",
            "Paris",
            Some("french"),
        ),
        ids(5),
    )
    .unwrap();
    let _ = (info, info2);
    let by = |f: &str| {
        info3
            .overview
            .stacks
            .iter()
            .find(|r| r.folder == f)
            .map(|r| (r.notes, r.cards, r.questions))
            .unwrap()
    };
    assert_eq!(
        by("french"),
        (1, 0, 1),
        "the note and question belong to the outer stack"
    );
    assert_eq!(
        by("french/verbs"),
        (0, 1, 0),
        "the card belongs to the inner stack"
    );

    let Doc::Card(doc) =
        parse_doc(&fs::read_to_string(d.0.join("french/verbs/bonjour.md")).unwrap()).unwrap()
    else {
        panic!("not a card")
    };
    assert_eq!(
        (doc.front.as_str(), doc.back.as_str()),
        ("Bonjour?", "Hello")
    );
    assert_eq!(doc.meta.tags, ["geo", "easy"]);
    let q =
        parse_doc(&fs::read_to_string(d.0.join("french/capital-of-france.md")).unwrap()).unwrap();
    assert_eq!(
        doc_meta(&q).title,
        "Capital of France?",
        "a question's title comes from its prompt"
    );
}

#[test]
pub(super) fn the_same_title_twice_gets_a_distinct_file_name_in_the_same_stack() {
    let (d, mut s) = vault("same");
    make(&mut s, 1, item(NewKind::Stack, "French", "", "", None)).unwrap();
    make(
        &mut s,
        2,
        item(NewKind::Note, "Plan", "a", "", Some("french")),
    )
    .unwrap();
    make(
        &mut s,
        3,
        item(NewKind::Note, "Plan", "b", "", Some("french")),
    )
    .unwrap();
    make(&mut s, 4, item(NewKind::Stack, "French", "", "", None)).unwrap();
    assert!(d.0.join("french/plan.md").is_file() && d.0.join("french/plan-2.md").is_file());
    assert!(
        d.0.join("french-2/_stack.md").is_file(),
        "a second top-level stack of that name"
    );
}

#[test]
pub(super) fn create_item_with_also_in_writes_referenced_by() {
    let (d, mut s) = vault("also-in");
    make(&mut s, 1, item(NewKind::Stack, "French", "", "", None)).unwrap();
    make(&mut s, 2, item(NewKind::Stack, "German", "", "", None)).unwrap();
    let mut card = item(NewKind::Card, "Word", "Chat", "Cat", Some("french"));
    card.also_in = Some("german");
    make(&mut s, 3, card).unwrap();
    let text = std::fs::read_to_string(d.0.join("french/word.md")).unwrap();
    assert!(text.contains("referenced_by: ["), "{text}");
    let expected_ulid = studyfrog_md::ulid::compose_ulid(ids(2).now_ms, ids(2).random);
    let ulid_str = studyfrog_md::ulid::format_ulid(expected_ulid);
    assert!(text.contains(&ulid_str));
}
