use super::*;

pub(super) fn cmd(line: &str) -> Command {
    parse_request(line).unwrap().cmd
}

pub(super) fn err(line: &str) -> String {
    parse_request(line).unwrap_err().1
}

#[test]
pub(super) fn words_are_split_by_spaces_quotes_and_escapes() {
    assert_eq!(
        tokenize(r#"a "b c"  d\ e "" f"#).unwrap(),
        ["a", "b c", "d e", "", "f"]
    );
    assert!(tokenize(r#"a "b"#).unwrap_err().contains("quote"));
}

#[test]
pub(super) fn navigation_and_the_simple_commands() {
    assert_eq!(cmd("nav home"), Command::Nav(Screen::Home));
    assert_eq!(cmd("nav items"), Command::Nav(Screen::Library));
    assert_eq!(cmd("nav assistant"), Command::Nav(Screen::Agent));
    assert_eq!(cmd("nav back"), Command::Back);
    assert_eq!(cmd("forward"), Command::Forward);
    for (line, c) in [
        ("state", Command::State),
        ("help", Command::Help(None)),
        ("notices", Command::Notices),
    ] {
        assert_eq!(cmd(line), c);
    }
    assert_eq!(cmd("settle"), Command::Settle);
    assert!(err("nav nowhere").contains("unknown screen nowhere"));
    assert!(err("frobnicate").contains("unknown command frobnicate"));
}

#[test]
pub(super) fn item_commands_take_their_fields_and_flags() {
    let created =
        cmd(r#"item create card "Two words" --text "front side" --answer back --stack french"#);
    let Command::Item(ItemCmd::Create(a)) = created else {
        panic!("{created:?}")
    };
    assert_eq!(
        (a.kind, a.title.as_str(), a.text.as_str()),
        (NewKind::Card, "Two words", "front side")
    );
    assert_eq!(
        (a.answer.as_str(), a.stack.as_deref()),
        ("back", Some("french"))
    );
    assert_eq!(
        cmd("item edit FLASHCARD_1 back new answer text"),
        Command::Item(ItemCmd::Edit(
            "FLASHCARD_1".into(),
            EditTarget::Field(1),
            "new answer text".into()
        ))
    );
    assert_eq!(
        cmd("item edit X field2 t"),
        Command::Item(ItemCmd::Edit("X".into(), EditTarget::Field(2), "t".into()))
    );
    assert_eq!(
        cmd("item color X none"),
        Command::Item(ItemCmd::Color("X".into(), None))
    );
    assert_eq!(
        cmd("item move X bio"),
        Command::Item(ItemCmd::Move("X".into(), "bio".into()))
    );
    assert!(err("item create box T").contains("unknown kind box"));
    assert!(err("item edit X").contains("missing field"));
    assert!(err("item create card T --stack").contains("--stack needs a value"));
}

#[test]
pub(super) fn stack_and_rehearse_commands() {
    assert_eq!(
        cmd("stack create Bio --parent sci"),
        Command::Stack(StackCmd::Create("Bio".into(), Some("sci".into())))
    );
    assert_eq!(
        cmd("stack move a"),
        Command::Stack(StackCmd::Move("a".into(), String::new()))
    );
    let setup = cmd("rehearse setup --preset all --mode answer --limit 5 --stack a --stack b");
    let Command::Rehearse(RehearseCmd::Setup(s)) = setup else {
        panic!()
    };
    assert_eq!(
        (s.preset, s.mode, s.limit.as_deref()),
        (
            Some(Preset::EverythingInOrder),
            Some(RunMode::Answer),
            Some("5")
        )
    );
    assert_eq!(s.stacks, ["a", "b"]);
    assert_eq!(
        cmd("rehearse rate 3"),
        Command::Rehearse(RehearseCmd::Rate(Rating::Good))
    );
    assert_eq!(
        cmd("rehearse mark hard"),
        Command::Rehearse(RehearseCmd::Mark(Difficulty::Difficult))
    );
    assert_eq!(
        cmd("rehearse answer la vie"),
        Command::Rehearse(RehearseCmd::Answer("la vie".into()))
    );
    assert!(err("rehearse rate great").contains("unknown rating"));
    assert!(err("rehearse").contains("unknown rehearse step"));
}

#[test]
pub(super) fn query_and_search_keep_their_text_as_written() {
    assert_eq!(
        cmd(r#"query title ~ "a b"  and type = card"#),
        Command::Query(r#"title ~ "a b"  and type = card"#.into())
    );
    assert_eq!(
        parse_words("search  le chat ").unwrap(),
        Command::Search("le chat".into(), false)
    );
    let j = json!({"id": 3, "cmd": "query", "args": ["type = card", "order by title"]}).to_string();
    assert_eq!(cmd(&j), Command::Query("type = card order by title".into()));
}
