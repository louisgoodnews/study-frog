#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0224: saving a choice question from the editor is refused, with a reason, when its options disagree with
//! its answer type, and the refused text is not written.

use studyfrog_md::parse::parse_doc;
use studyfrog_ui::edit_form::{apply_form, form_from_doc};
use studyfrog_ui::view::choice_body::AnswerType;

const QUESTION: &str = "---\nid: 01H7V0KXYZ0000000000000002\nkind: question\ntitle: ATP\n---\nWhich organelle makes ATP?\n\n- [ ] Ribosome\n- [x] Mitochondrion\n???\nMitochondrion\n";

/// Applies a form whose answer type and prompt are the given ones; returns the saved prompt or the refusal.
fn save(answer_type: AnswerType, prompt: &str) -> Result<String, String> {
    let doc = parse_doc(QUESTION).expect("the fixture parses");
    let mut form = form_from_doc(&doc);
    form.answer_type = answer_type;
    form.fields[0].text = prompt.to_owned();
    apply_form(&doc, &form).map(|d| match d {
        studyfrog_md::doc::Doc::Question(q) => q.prompt,
        other => panic!("expected a question: {other:?}"),
    })
}

#[test]
fn a_choice_edit_that_leaves_no_correct_option_is_refused_with_a_reason() {
    let why = save(
        AnswerType::Single,
        "Which organelle makes ATP?\n\n- [ ] Ribosome\n- [ ] Mitochondrion",
    )
    .expect_err("refused");
    assert!(why.contains("Nothing was saved"), "{why}");
}

#[test]
fn an_option_left_without_text_is_refused_not_saved() {
    let why =
        save(AnswerType::Single, "Which?\n\n- [ ] \n- [x] Mitochondrion").expect_err("refused");
    assert!(why.contains("an option has no text"), "{why}");
}

#[test]
fn an_agreeing_choice_edit_is_saved() {
    let saved = save(
        AnswerType::Multiple,
        "Which?\n\n- [x] Ribosome\n- [x] Mitochondrion",
    )
    .expect("saved");
    assert!(saved.contains("- [x] Ribosome"), "{saved}");
}

#[test]
fn open_text_is_not_checked_for_options() {
    assert!(save(AnswerType::Open, "Which?\n\n- [x] Mitochondrion").is_ok());
}
