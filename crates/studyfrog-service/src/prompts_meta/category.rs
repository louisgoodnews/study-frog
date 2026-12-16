//! The groups the prompt library lists its prompts under, and the group a prompt belongs to.

/// The group a prompt is listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptCategory {
    /// Flashcards, questions, a whole stack, notes.
    ContentGeneration,
    /// A dialogue with a tutor or an examiner.
    InteractiveTutoring,
    /// Explanations, concept maps, summaries, critiques.
    AnalysisAndInsights,
}

/// Every category, in the order of the tabs.
pub const CATEGORIES: [PromptCategory; 3] = [
    PromptCategory::ContentGeneration,
    PromptCategory::InteractiveTutoring,
    PromptCategory::AnalysisAndInsights,
];

/// The name shown on the category's tab.
pub fn category_name(category: PromptCategory) -> &'static str {
    match category {
        PromptCategory::ContentGeneration => "Create content",
        PromptCategory::InteractiveTutoring => "Tutoring",
        PromptCategory::AnalysisAndInsights => "Analysis",
    }
}

/// The category of the prompt `id`.
pub fn category_of(id: &str) -> PromptCategory {
    match id {
        "exam" | "socratic" => PromptCategory::InteractiveTutoring,
        "explain" | "concept_map" | "summary" | "critique" => PromptCategory::AnalysisAndInsights,
        _ => PromptCategory::ContentGeneration,
    }
}
