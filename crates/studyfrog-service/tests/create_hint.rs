#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A hint typed in the create dialog is saved with a card or a question and read back; other kinds write none (STORY-0326).

use std::fs;

use studyfrog_md::hint::hint_of;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::create::IdSource;
use studyfrog_service::content::load_item_content;
use studyfrog_service::create_more::{NewItem, NewKind, create_item};
use studyfrog_service::session::open_vault;

fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

fn item(kind: NewKind, title: &'static str, hint: &'static str) -> NewItem<'static> {
    NewItem {
        hint,
        answer_type: None,
        source: None,
        kind,
        title,
        text: "What is a delta?",
        answer: "A change",
        tags: &[],
        parent: Some("french"),
        priority: None,
        difficulty: None,
        also_in: None,
    }
}

#[test]
fn a_card_and_a_question_keep_their_hint_and_a_note_writes_none() {
    let dir = std::env::temp_dir().join(format!("studyfrog-hint-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (mut s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    let stack = item(NewKind::Stack, "French", "");
    let stack = NewItem {
        parent: None,
        ..stack
    };
    create_item(&mut s, &stack, ids(1)).unwrap();
    let hint = "Think of the Greek letter.";
    create_item(&mut s, &item(NewKind::Card, "Delta", hint), ids(2)).unwrap();
    create_item(&mut s, &item(NewKind::Question, "Quest", hint), ids(3)).unwrap();
    create_item(&mut s, &item(NewKind::Note, "Memo", hint), ids(4)).unwrap();

    let card = fs::read_to_string(dir.join("french/delta.md")).unwrap();
    assert_eq!(hint_of(&parse_doc(&card).unwrap()), hint, "{card}");
    let question = fs::read_to_string(dir.join("french/quest.md")).unwrap();
    assert_eq!(hint_of(&parse_doc(&question).unwrap()), hint, "{question}");
    let note = fs::read_to_string(dir.join("french/memo.md")).unwrap();
    assert!(!note.contains("hint"), "{note}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_rehearsal_content_of_a_hinted_card_carries_the_hint() {
    let dir = std::env::temp_dir().join(format!("studyfrog-hint-view-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (mut s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    let stack = NewItem {
        parent: None,
        ..item(NewKind::Stack, "French", "")
    };
    create_item(&mut s, &stack, ids(1)).unwrap();
    let hint = "Think of the Greek letter.";
    let (_, created) = create_item(&mut s, &item(NewKind::Card, "Delta", hint), ids(2)).unwrap();
    let uid = created.uid.expect("the card has an id");
    let content = load_item_content(&s, uid).unwrap();
    assert_eq!(content.hint, hint);
    let _ = fs::remove_dir_all(&dir);
}
