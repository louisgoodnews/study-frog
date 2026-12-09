//! Language choice: the exact tag, then the same language, then English.

use unic_langid::LanguageIdentifier;

use crate::error::I18nError;

/// Parse a language tag such as `de` or `de-AT`.
pub fn parse_tag(tag: &str) -> Result<LanguageIdentifier, I18nError> {
    tag.parse::<LanguageIdentifier>()
        .map_err(|_| I18nError::Language {
            tag: tag.to_owned(),
        })
}

/// Index in `available` of the language to use for `wanted`, or `english` when none matches.
pub fn choose(
    available: &[LanguageIdentifier],
    wanted: &LanguageIdentifier,
    english: usize,
) -> usize {
    available
        .iter()
        .position(|language| language == wanted)
        .or_else(|| {
            available
                .iter()
                .position(|language| language.language == wanted.language)
        })
        .unwrap_or(english)
}
