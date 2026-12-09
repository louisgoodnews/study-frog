//! Lookup order: the selected language, then English, then the key itself.

use std::borrow::Cow;

use fluent_bundle::FluentArgs;
use studyfrog_i18n::{I18nError, load_catalogue, load_embedded, t, t_with, try_t};

const ENGLISH: &str = "only-english = English only\nshared = English shared\n";
const GERMAN: &str = "shared = Deutsch geteilt\n";

#[test]
fn a_key_missing_in_the_selected_language_returns_the_english_text() {
    let catalogue = load_catalogue("de", &[("en", ENGLISH), ("de", GERMAN)]).expect("loads");
    assert_eq!(t(&catalogue, "only-english"), "English only");
    assert_eq!(t(&catalogue, "shared"), "Deutsch geteilt");
}

#[test]
fn a_key_missing_in_both_languages_returns_the_key_itself() {
    let catalogue = load_catalogue("de", &[("en", ENGLISH), ("de", GERMAN)]).expect("loads");
    assert_eq!(t(&catalogue, "nowhere-key"), "nowhere-key");
    assert!(matches!(
        try_t(&catalogue, "nowhere-key"),
        Err(I18nError::MissingKey { ref key }) if key == "nowhere-key"
    ));
}

#[test]
fn a_language_without_a_source_uses_english() {
    let catalogue = load_catalogue("fr-CA", &[("en", ENGLISH), ("de", GERMAN)]).expect("loads");
    assert_eq!(t(&catalogue, "shared"), "English shared");
}

#[test]
fn a_region_falls_back_to_its_language() {
    let catalogue = load_catalogue("de-AT", &[("en", ENGLISH), ("de", GERMAN)]).expect("loads");
    assert_eq!(t(&catalogue, "shared"), "Deutsch geteilt");
}

#[test]
fn a_found_key_is_borrowed_from_the_catalogue() {
    let catalogue = load_embedded("en").expect("embedded English loads");
    let text = t(&catalogue, "common-ok");
    assert_eq!(text, "OK");
    assert!(matches!(text, Cow::Borrowed(_)));
}

#[test]
fn arguments_fill_the_placeholders() {
    let catalogue = load_embedded("en").expect("embedded English loads");
    let mut args = FluentArgs::new();
    args.set("name", "Ahmad");
    let text = t_with(&catalogue, "common-greeting", &args);
    assert!(text.contains("Ahmad"), "got {text:?}");
    assert!(text.starts_with("Hello, "), "got {text:?}");
}
