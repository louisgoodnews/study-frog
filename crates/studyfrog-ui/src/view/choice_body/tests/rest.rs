use super::*;

/// Checks that one correct option agrees with the single-choice type only.
#[test]
pub(in crate::view::choice_body::tests) fn one_correct_option_agrees_with_single_only() {
    let one = vec![row("a", true), row("b", false)];
    assert!(agrees(AnswerType::Single, &one));
    assert!(!agrees(AnswerType::Multiple, &one));
}

/// Checks that an open answer type has no options.
#[test]
pub(in crate::view::choice_body::tests) fn open_text_has_no_options() {
    assert!(agrees(AnswerType::Open, &[]));
    assert!(!agrees(AnswerType::Open, &[row("a", true)]));
}

/// Checks that the open-text confirmation applies only to bodies with options.
#[test]
pub(in crate::view::choice_body::tests) fn open_text_confirmation_applies_only_to_choice_bodies() {
    assert!(open_text_needs_confirm("Q\n\n- [ ] a\n- [x] b"));
    assert!(!open_text_needs_confirm("Just a prompt"));
}

/// Checks that the open-text body drops the option markers and keeps the prompt.
#[test]
pub(in crate::view::choice_body::tests) fn open_text_body_drops_the_option_markers() {
    assert_eq!(open_text_body("Q\n\n- [ ] a\n- [x] b"), "Q");
}

/// Checks that a body that agrees with its answer type can be saved.
#[test]
pub(in crate::view::choice_body::tests) fn a_body_that_agrees_with_its_type_can_be_saved() {
    assert_eq!(
        body_refusal(AnswerType::Single, "Q\n\n- [ ] a\n- [x] b"),
        None
    );
    assert_eq!(
        body_refusal(AnswerType::Multiple, "Q\n\n- [x] a\n- [x] b"),
        None
    );
    assert_eq!(body_refusal(AnswerType::Open, "Q\n\n- [x] a"), None);
}

/// Checks that a choice body with no correct option is refused.
#[test]
pub(in crate::view::choice_body::tests) fn a_body_with_no_correct_option_is_refused_for_a_choice_type()
 {
    let single = body_refusal(AnswerType::Single, "Q\n\n- [ ] a\n- [ ] b");
    assert_eq!(single.as_deref(), Some(refusal(AnswerType::Single)));
    let multiple = body_refusal(AnswerType::Multiple, "Q\n\n- [x] a\n- [ ] b");
    assert_eq!(multiple.as_deref(), Some(refusal(AnswerType::Multiple)));
}

/// Checks that an option with no text is refused and not saved.
#[test]
pub(in crate::view::choice_body::tests) fn an_option_without_text_is_refused_not_saved() {
    let why = body_refusal(AnswerType::Single, "Q\n\n- [ ] \n- [x] b").expect("refused");
    assert!(why.contains("an option has no text"), "{why}");
}

/// Checks that a choice body with no prompt is refused.
#[test]
pub(in crate::view::choice_body::tests) fn a_body_without_a_prompt_is_refused_for_a_choice_type() {
    let why = body_refusal(AnswerType::Single, "- [ ] a\n- [x] b").expect("refused");
    assert!(why.contains("there is no prompt text"), "{why}");
}

/// Checks that every answer type name reads back as the same type.
#[test]
pub(in crate::view::choice_body::tests) fn answer_type_names_round_trip() {
    for t in [AnswerType::Open, AnswerType::Single, AnswerType::Multiple] {
        assert_eq!(answer_type_named(answer_type_name(t)), Some(t));
    }
    assert_eq!(answer_type_named("essay"), None);
    assert_eq!(stated_type(None), AnswerType::Open);
}
