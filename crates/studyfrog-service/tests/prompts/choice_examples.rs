use super::*;
use studyfrog_md::choice::{correct_count, is_multiple, parse_choice};

/// The worked example of a choice prompt, read by the importer: every row is a question with an
/// answer type, and its front parses as a choice block with the right number of correct options.
#[test]
pub(super) fn the_choice_examples_import_as_questions_of_their_answer_type() {
    for (id, want_type, multiple) in [
        ("questions_single", "single", false),
        ("questions_multiple", "multiple", true),
    ] {
        let source = PROMPTS.iter().find(|s| s.id == id).unwrap();
        let example = example_of(source.text).unwrap();
        let r = read_csv(example.as_bytes(), &CsvOptions::default()).unwrap();
        assert!(r.problems.is_empty(), "{id}: {:?}", r.problems);
        assert!(!r.bundle.items.is_empty(), "{id} has no rows");
        for it in &r.bundle.items {
            assert_eq!(it.kind, ItemKind::Question, "{id}");
            let at = it
                .extra
                .iter()
                .find(|(k, _)| k == "answer_type")
                .map(|(_, v)| v.as_str());
            assert_eq!(at, Some(want_type), "{id}");
            let block =
                parse_choice(&it.text).unwrap_or_else(|e| panic!("{id}: {e:?} in {:?}", it.text));
            assert_eq!(is_multiple(&block), multiple, "{id}");
            if !multiple {
                assert_eq!(correct_count(&block), 1, "{id}");
            } else {
                assert!(correct_count(&block) >= 2, "{id}");
            }
        }
    }
}

/// The text of each choice prompt names its answer format, so a silent change fails the build.
#[test]
pub(super) fn the_choice_prompts_fix_their_answer_format() {
    let single = prompt_of(PROMPTS.iter().find(|s| s.id == "questions_single").unwrap()).text;
    let multiple = prompt_of(
        PROMPTS
            .iter()
            .find(|s| s.id == "questions_multiple")
            .unwrap(),
    )
    .text;
    assert!(
        single.contains("Exactly one option is right")
            && !single.contains("one or more options are right")
    );
    assert!(
        multiple.contains("One or more options are right")
            && !multiple.contains("Exactly one option is right")
    );
    for t in [&single, &multiple] {
        assert!(t.contains("answer_type") && t.contains("- [x] ") && t.contains("- [ ] "));
    }
}
