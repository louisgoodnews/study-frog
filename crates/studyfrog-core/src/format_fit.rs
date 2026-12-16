//! The two item formats the format-fit report compares: a card and a question (STORY-0329). Pure.

/// The format an item is presented in: a card (prompt and answer side) or a question (prompt with a reference answer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FitFormat {
    /// A flashcard.
    Card,
    /// A question with a reference answer, graded by the language model.
    Question,
}

/// Every format the report covers, in a fixed order.
pub const FIT_FORMATS: [FitFormat; 2] = [FitFormat::Card, FitFormat::Question];

/// The persisted word of a format.
pub fn fit_format_name(f: FitFormat) -> &'static str {
    match f {
        FitFormat::Card => "card",
        FitFormat::Question => "question",
    }
}

/// The format for a persisted word; `None` for an unknown word.
pub fn fit_format_from_name(name: &str) -> Option<FitFormat> {
    FIT_FORMATS
        .into_iter()
        .find(|f| fit_format_name(*f) == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_unknown_words_are_rejected() {
        for f in FIT_FORMATS {
            assert_eq!(fit_format_from_name(fit_format_name(f)), Some(f));
        }
        assert_eq!(fit_format_from_name("flip"), None);
    }
}
