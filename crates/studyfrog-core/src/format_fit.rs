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

/// The longest back or reference answer a card or question suits, in estimated tokens (DEC-0078).
pub const LONG_ANSWER_TOKENS: usize = 100;

/// The estimated tokens of a text: one token per four characters, rounded up, as the prompt budget counts them.
pub fn token_estimate(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

/// The format a long answer suits better (DEC-0078): a card with a long back suggests a question, and a question with
/// a long reference suggests a card. `None` when the answer is within the limit.
pub fn better_fit_for_long(format: FitFormat, answer: &str) -> Option<FitFormat> {
    if token_estimate(answer) <= LONG_ANSWER_TOKENS {
        return None;
    }
    Some(match format {
        FitFormat::Card => FitFormat::Question,
        FitFormat::Question => FitFormat::Card,
    })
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

    #[test]
    fn an_answer_of_exactly_the_limit_is_not_too_long() {
        let at_limit = "a".repeat(LONG_ANSWER_TOKENS * 4);
        assert_eq!(token_estimate(&at_limit), LONG_ANSWER_TOKENS);
        assert_eq!(better_fit_for_long(FitFormat::Card, &at_limit), None);
        let over = format!("{at_limit}a");
        assert_eq!(
            better_fit_for_long(FitFormat::Card, &over),
            Some(FitFormat::Question)
        );
        assert_eq!(
            better_fit_for_long(FitFormat::Question, &over),
            Some(FitFormat::Card)
        );
    }
}
