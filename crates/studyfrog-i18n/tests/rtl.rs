#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Right-to-left text (DEC-0084 follow-up): Arabic letters take their joined forms, and a right-to-left line is put in
//! visual order before it is drawn left to right.

use studyfrog_i18n::visual::{is_rtl, visual};
use studyfrog_i18n::{load_catalogue, t};

#[test]
fn arabic_letters_take_their_joined_forms_and_the_line_is_visual() {
    // seen (initial), lam-alef (final ligature), meem (isolated), then the whole line reversed for display.
    assert_eq!(visual("سلام"), "\u{FEE1}\u{FEFC}\u{FEB3}");
}

#[test]
fn hebrew_is_reversed_and_latin_runs_keep_their_order() {
    assert_eq!(visual("שלום"), "םולש");
    assert_eq!(visual("Hello שלום"), "םולש Hello");
}

#[test]
fn only_the_right_to_left_languages_are_flagged() {
    for tag in ["ar", "he", "fa", "ur"] {
        assert!(is_rtl(tag), "{tag}");
    }
    for tag in ["en", "hi", "th", "el"] {
        assert!(!is_rtl(tag), "{tag}");
    }
}

#[test]
fn a_right_to_left_selection_shows_visual_text_and_english_shows_logical_text() {
    let sources = [("en", "greeting = Hello"), ("ar", "greeting = سلام")];
    let arabic = load_catalogue("ar", &sources).unwrap();
    assert_eq!(t(&arabic, "greeting"), "\u{FEE1}\u{FEFC}\u{FEB3}");
    let english = load_catalogue("en", &sources).unwrap();
    assert_eq!(t(&english, "greeting"), "Hello");
}
