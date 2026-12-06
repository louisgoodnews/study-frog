#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Running queries over items: which items match, for comparisons, text, stacks and subjects.

mod common;

use common::found;

#[test]
fn comparisons_on_text_enumerations_and_numbers() {
    assert_eq!(
        found(""),
        ["Bonjour", "Être", "Prime numbers", "Derivatives"]
    );
    assert_eq!(found("type = card"), ["Bonjour", "Être"]);
    assert_eq!(
        found("type IN (note, question)"),
        ["Prime numbers", "Derivatives"]
    );
    assert_eq!(found("status = learning"), ["Bonjour"]);
    assert_eq!(
        found("status NOT IN (new, learning)"),
        ["Être", "Prime numbers"]
    );
    assert_eq!(found("familiarity < 0.5"), ["Bonjour"]);
    assert_eq!(found("familiarity >= 90%"), ["Être"]);
    assert_eq!(found("reviews >= 4 AND reviews < 11"), ["Bonjour"]);
    assert_eq!(found("priority >= high"), ["Prime numbers", "Derivatives"]);
    assert_eq!(found("priority = medium"), ["Bonjour", "Être"]);
}

#[test]
fn text_is_compared_without_regard_to_case_and_searches_title_and_body() {
    assert_eq!(found("title = bonjour"), ["Bonjour"]);
    assert_eq!(found("title ~ \"NUMB\""), ["Prime numbers"]);
    assert_eq!(found("text ~ divisors"), ["Prime numbers"]);
    assert_eq!(
        found("text ~ \"good morning\" OR text ~ derivatives"),
        ["Bonjour", "Derivatives"]
    );
    assert_eq!(found("title !~ e"), ["Bonjour"]);
    assert_eq!(found("path ~ maths/"), ["Prime numbers", "Derivatives"]);
    assert_eq!(found("tag = exam"), ["Bonjour", "Derivatives"]);
    assert_eq!(found("tag != exam"), ["Être", "Prime numbers"]);
}

#[test]
fn a_stack_includes_the_stacks_below_it_and_is_named_by_folder_or_title() {
    assert_eq!(found("stack = french"), ["Bonjour", "Être"]);
    assert_eq!(found("stack = \"french/verbs\""), ["Être"]);
    assert_eq!(found("stack = Verbs"), ["Être"]);
    assert_eq!(
        found("stack = mathematics"),
        ["Prime numbers", "Derivatives"]
    );
    assert_eq!(
        found("stack IN (verbs, maths)"),
        ["Être", "Prime numbers", "Derivatives"]
    );
}

#[test]
fn subjects_and_teachers_with_commas_are_matched_whole() {
    assert_eq!(found("teacher = \"Prof. Dr. Künkelmann, Harry\""), ["Être"]);
    assert_eq!(
        found("subject = maths OR subject = languages"),
        ["Être", "Prime numbers"]
    );
    assert_eq!(found("subject IS EMPTY"), ["Bonjour", "Derivatives"]);
    assert_eq!(found("teacher IS NOT EMPTY"), ["Être"]);
}
