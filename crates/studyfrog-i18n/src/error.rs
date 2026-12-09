//! Catalogue errors. One enum for parse, bundle, language-tag and missing-key failures.

use fluent_syntax::parser::ParserError;

/// A catalogue that could not be built, or a key that is missing from every language.
#[derive(Debug, thiserror::Error)]
pub enum I18nError {
    /// A `.ftl` source did not parse. The parser errors are kept as the parser reported them.
    #[error("catalogue `{language}` does not parse: {}", describe_parse(.errors))]
    Parse {
        /// The language tag of the source.
        language: String,
        /// Every error the Fluent parser reported for the source.
        errors: Vec<ParserError>,
    },
    /// A parsed resource could not be added to its bundle, for example a duplicate message id.
    #[error("catalogue `{language}` cannot be bundled: {message}")]
    Bundle {
        /// The language tag of the source.
        language: String,
        /// The Fluent errors, joined with `; `.
        message: String,
    },
    /// A language tag is not a valid BCP 47 tag.
    #[error("language tag `{tag}` is not valid")]
    Language {
        /// The tag as it was given.
        tag: String,
    },
    /// No source for English was supplied. English is the fallback, so it is required.
    #[error("no English catalogue was supplied")]
    NoEnglish,
    /// The key is in neither the selected language nor English.
    #[error("key `{key}` is in no catalogue")]
    MissingKey {
        /// The key that was looked up.
        key: String,
    },
}

/// Join parser errors into one line for the `Display` text of [`I18nError::Parse`].
fn describe_parse(errors: &[ParserError]) -> String {
    errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}
