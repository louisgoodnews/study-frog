#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Creating a choice question (EPIC-072, STORY-0223): the answer type goes to the front matter, the option lines
//! must agree with it, and the written file reads back as a choice item.

use std::fs;
use std::path::PathBuf;

use studyfrog_md::choice::{correct_count, parse_choice};
use studyfrog_md::doc::Doc;
use studyfrog_md::extra::extra_value;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::create::IdSource;
use studyfrog_service::create_more::{NewItem, NewKind, create_item};
use studyfrog_service::session::{ServiceError, VaultSession, open_vault};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn vault(label: &str) -> (Dir, VaultSession) {
    let dir = std::env::temp_dir().join(format!("studyfrog-choice-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (Dir(dir), s)
}

fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

fn item(
    kind: NewKind,
    title: &'static str,
    text: &'static str,
    answer_type: Option<&'static str>,
    parent: Option<&'static str>,
) -> NewItem<'static> {
    NewItem {
        answer_type,
        source: None,
        kind,
        title,
        text,
        answer: "",
        tags: &[],
        parent,
        priority: None,
        difficulty: None,
        also_in: None,
    }
}

fn make_stack(s: &mut VaultSession) {
    create_item(s, &item(NewKind::Stack, "French", "", None, None), ids(1)).unwrap();
}

fn refusal(r: Result<(), ServiceError>) -> String {
    match r {
        Err(ServiceError::Invalid(m)) => m,
        other => panic!("expected a refusal: {other:?}"),
    }
}

#[test]
fn a_single_choice_question_is_written_with_its_answer_type_and_reads_back_as_a_choice() {
    let (d, mut s) = vault("single");
    make_stack(&mut s);
    let body = "Which organelle makes ATP?\n\n- [ ] Ribosome\n- [x] Mitochondrion";
    let q = item(
        NewKind::Question,
        "atp",
        body,
        Some("single"),
        Some("french"),
    );
    let made = create_item(&mut s, &q, ids(2)).unwrap().1;
    let doc = parse_doc(&fs::read_to_string(d.0.join(&made.path)).unwrap()).unwrap();
    assert_eq!(extra_value(&doc, "answer_type").as_deref(), Some("single"));
    let block = parse_choice(&prompt_of(&doc)).expect("the saved body is a choice");
    assert_eq!(correct_count(&block), 1);
    assert_eq!(block.options.len(), 2);
}

#[test]
fn a_multiple_select_question_needs_two_or_more_correct_options() {
    let (_d, mut s) = vault("multi");
    make_stack(&mut s);
    let one_correct = "Pick\n\n- [ ] a\n- [x] b";
    let q = item(
        NewKind::Question,
        "m",
        one_correct,
        Some("multiple"),
        Some("french"),
    );
    let why = refusal(create_item(&mut s, &q, ids(2)).map(drop));
    assert!(
        why.contains("does not match the answer type multiple"),
        "{why}"
    );
    let two = "Pick\n\n- [x] a\n- [x] b\n- [ ] c";
    let q = item(
        NewKind::Question,
        "m2",
        two,
        Some("multiple"),
        Some("french"),
    );
    assert!(create_item(&mut s, &q, ids(3)).is_ok());
}

#[test]
fn options_disagree_with_open_text_and_a_single_choice_needs_exactly_one_correct() {
    let (_d, mut s) = vault("disagree");
    make_stack(&mut s);
    let open = "Q\n\n- [x] a\n- [ ] b";
    // Open text needs a reference answer, so the option lines are the only thing that can disagree here.
    let q = NewItem {
        answer: "a",
        ..item(NewKind::Question, "o", open, Some("open"), Some("french"))
    };
    let why = refusal(create_item(&mut s, &q, ids(2)).map(drop));
    assert!(why.contains("does not match the answer type open"), "{why}");
    let two_correct = "Q\n\n- [x] a\n- [x] b";
    let q = item(
        NewKind::Question,
        "s",
        two_correct,
        Some("single"),
        Some("french"),
    );
    let why = refusal(create_item(&mut s, &q, ids(3)).map(drop));
    assert!(
        why.contains("does not match the answer type single"),
        "{why}"
    );
}

#[test]
fn the_option_template_the_dialog_writes_is_a_parseable_choice_item() {
    let (d, mut s) = vault("template");
    make_stack(&mut s);
    let template = "Pick one\n\n- [ ] Option 1\n- [x] Option 2";
    let q = item(
        NewKind::Question,
        "t",
        template,
        Some("single"),
        Some("french"),
    );
    let made = create_item(&mut s, &q, ids(2)).unwrap().1;
    let doc = parse_doc(&fs::read_to_string(d.0.join(&made.path)).unwrap()).unwrap();
    let block = parse_choice(&prompt_of(&doc)).expect("a template is a choice from the start");
    assert_eq!(block.options.len(), 2);
}

/// The option lines of a question live in its prompt (the text before its answer separator).
fn prompt_of(doc: &Doc) -> String {
    match doc {
        Doc::Question(q) => q.prompt.clone(),
        other => panic!("expected a question: {other:?}"),
    }
}
