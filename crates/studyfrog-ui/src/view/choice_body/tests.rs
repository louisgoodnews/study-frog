mod rest;

use super::*;

/// Builds a choice row with the given text and whether it is correct.
pub(in crate::view::choice_body) fn row(text: &str, correct: bool) -> Row {
    Row {
        text: text.to_owned(),
        correct,
    }
}

/// Checks that an open answer body is kept exactly as the prompt.
#[test]
fn open_body_is_the_prompt_unchanged() {
    assert_eq!(
        create_body("What is 2+2?", AnswerType::Open),
        "What is 2+2?"
    );
}

/// Checks that the single-choice template has one wrong and one correct option.
#[test]
fn single_template_has_one_wrong_and_one_correct_option() {
    assert_eq!(
        create_body("Pick one", AnswerType::Single),
        "Pick one\n\n- [ ] Option 1\n- [x] Option 2"
    );
}

/// Checks that the multiple-choice template has two correct options.
#[test]
fn multiple_template_has_two_correct_options() {
    assert_eq!(
        create_body("Pick all", AnswerType::Multiple),
        "Pick all\n\n- [x] Option 1\n- [x] Option 2"
    );
}

/// Checks that the choice templates are read back as choice items of their own type.
#[test]
fn choice_templates_are_read_back_as_choice_items() {
    for t in [AnswerType::Single, AnswerType::Multiple] {
        let body = create_body("Pick", t);
        let block = block_of(&body).expect("a new choice item parses as a choice");
        assert_eq!(block.prompt, "Pick");
        assert!(
            agrees(t, &rows_of(&block)),
            "{t:?} template must agree with its type"
        );
    }
}

/// Checks that a prompt with options keeps its options when it is read back.
#[test]
fn prompt_with_options_keeps_its_options() {
    let body = "Q\n\n- [ ] a\n- [x] b";
    assert_eq!(create_body(body, AnswerType::Multiple), body);
}

/// Checks that rendered options are read back as the same options.
#[test]
fn rendered_options_are_read_back_as_the_same_options() {
    let rows = vec![row("Ribosome", false), row("Mitochondrion", true)];
    let body = render("Which organelle makes ATP?", &rows);
    let block = block_of(&body).expect("the rendered body is a choice");
    assert_eq!(rows_of(&block), rows);
}

/// Checks that an empty prompt renders only the option lines.
#[test]
fn an_empty_prompt_renders_the_options_alone() {
    assert_eq!(render("", &[row("a", true)]), "- [x] a");
}

/// Checks that a body with no correct option agrees with no choice type.
#[test]
fn zero_correct_options_do_not_agree_with_any_choice_type() {
    let none = vec![row("a", false), row("b", false)];
    assert!(!agrees(AnswerType::Single, &none));
    assert!(!agrees(AnswerType::Multiple, &none));
}
