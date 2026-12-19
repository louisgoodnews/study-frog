use super::*;

/// The question prompts offer the intake as a choice: write now by default, or ask first (STORY-0333).
#[test]
pub(super) fn the_question_prompts_offer_the_intake_and_write_now_is_the_default() {
    for id in ["questions", "questions_single", "questions_multiple"] {
        let source = PROMPTS.iter().find(|s| s.id == id).unwrap();
        let first = params_of(id)[0];
        assert_eq!(first.key, "intake", "{id}");
        assert_eq!(first.options[0].0, "Write now", "{id}");
        assert_eq!(first.options[1].0, "Ask first", "{id}");
        let default = prompt_of(source).text;
        assert!(
            default.contains("Write the file straight away")
                && !default.contains("MANDATORY intake"),
            "{id}"
        );
        assert!(!default.contains("{{"), "{id}");
    }
}

/// The orientation questions of the intake are fixed in the text, so a silent change fails the build.
#[test]
pub(super) fn the_ask_first_intake_asks_format_number_topic_and_source_before_writing() {
    let source = PROMPTS.iter().find(|s| s.id == "questions_single").unwrap();
    let asked = prompt_with(source, &[("intake", 1)]).text;
    assert!(asked.contains("MANDATORY intake"), "{asked}");
    for part in [
        "Answer format",
        "Number of questions",
        "Topic",
        "Source",
        "Only after the user has answered",
    ] {
        assert!(asked.contains(part), "missing {part:?}");
    }
    assert!(!asked.contains("Write the file straight away"));
    assert!(!asked.contains("{{"));
}
