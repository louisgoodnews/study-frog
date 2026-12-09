//! A malformed `.ftl` source is an error that carries the parser's errors, never a panic.

use studyfrog_i18n::{I18nError, load_catalogue};

#[test]
fn a_malformed_source_returns_the_parser_error() {
    let result = load_catalogue("en", &[("en", "broken = { $x\n")]);
    let Err(I18nError::Parse { language, errors }) = result else {
        panic!("expected a parse error");
    };
    assert_eq!(language, "en");
    assert!(!errors.is_empty(), "the parser error must be carried");
}

#[test]
fn the_parse_error_message_names_the_language() {
    let Err(error) = load_catalogue("en", &[("en", "broken = { $x\n")]) else {
        panic!("expected a parse error");
    };
    let text = error.to_string();
    assert!(text.contains("`en`"), "got {text:?}");
    assert!(text.contains("does not parse"), "got {text:?}");
}

#[test]
fn a_catalogue_without_english_is_an_error() {
    let result = load_catalogue("de", &[("de", "shared = Hallo\n")]);
    assert!(matches!(result, Err(I18nError::NoEnglish)));
}

#[test]
fn a_bad_language_tag_is_an_error() {
    let result = load_catalogue("not a tag!", &[("en", "a = b\n")]);
    assert!(matches!(result, Err(I18nError::Language { .. })));
}
