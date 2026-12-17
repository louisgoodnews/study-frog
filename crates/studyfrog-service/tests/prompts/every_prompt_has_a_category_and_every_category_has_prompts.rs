use super::*;

#[test]
pub(super) fn every_prompt_has_a_category_and_every_category_has_prompts() {
    for category in CATEGORIES {
        let ids: Vec<_> = PROMPTS
            .iter()
            .filter(|p| category_of(p.id) == category)
            .map(|p| p.id)
            .collect();
        assert!(!ids.is_empty(), "{}", category_name(category));
    }
    assert_eq!(category_of("exam"), PromptCategory::InteractiveTutoring);
    assert_eq!(category_of("socratic"), PromptCategory::InteractiveTutoring);
    assert_eq!(category_of("flashcards"), PromptCategory::ContentGeneration);
    assert_eq!(
        category_of("concept_map"),
        PromptCategory::AnalysisAndInsights
    );
}

#[test]
pub(super) fn a_chosen_option_is_put_into_the_text_and_the_default_is_the_first() {
    let explain = PROMPTS.iter().find(|p| p.id == "explain").unwrap();
    assert!(prompt_of(explain).text.contains("at all three levels."));
    let technical = prompt_with(explain, &[("depth", 3)]).text;
    assert!(
        technical.contains("the technical level only"),
        "{technical}"
    );
    let exam = PROMPTS.iter().find(|p| p.id == "exam").unwrap();
    assert!(prompt_of(exam).text.contains("Ask 3 challenging"));
    assert!(
        prompt_with(exam, &[("count", 1)])
            .text
            .contains("Ask 5 challenging")
    );
}

#[test]
pub(super) fn no_choice_leaves_a_placeholder_and_a_bad_index_falls_back_to_the_default() {
    for source in PROMPTS {
        for param in params_of(source.id) {
            for at in 0..=param.options.len() {
                let text = prompt_with(source, &[(param.key, at)]).text;
                assert!(!text.contains("{{"), "{} option {at}", source.id);
            }
        }
    }
    let explain = PROMPTS.iter().find(|p| p.id == "explain").unwrap();
    assert_eq!(
        prompt_with(explain, &[("depth", 99)]).text,
        prompt_of(explain).text
    );
}
