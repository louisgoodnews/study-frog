//! The language rule of read-aloud (STORY-0272, DEC-0045): English cards only; German, other and unset languages are
//! disabled with the English-only message, and the voice check comes after it.

use studyfrog_speech::ModelState;
use studyfrog_speech::read_language::{MESSAGE_ENGLISH_ONLY, is_english, read_aloud_reason};
use studyfrog_speech::read_state::NO_VOICE_MESSAGE;

fn installed() -> ModelState {
    ModelState::Installed
}

fn missing() -> ModelState {
    ModelState::Missing("model.onnx".to_string())
}

#[test]
fn english_spellings_are_english() {
    for value in ["en", "EN", "en-GB", "en_US", " English ", "english"] {
        assert!(is_english(Some(value)), "{value:?} should be English");
    }
}

#[test]
fn other_and_unset_languages_are_not_english() {
    for value in ["de", "German", "de-DE", "fr", "", "   ", "eng", "enough"] {
        assert!(!is_english(Some(value)), "{value:?} should not be English");
    }
    assert!(!is_english(None));
}

#[test]
fn english_card_with_voice_is_enabled() {
    assert_eq!(read_aloud_reason(Some("en"), &installed()), None);
}

#[test]
fn english_card_without_voice_gets_the_voice_message() {
    assert_eq!(
        read_aloud_reason(Some("en"), &missing()),
        Some(NO_VOICE_MESSAGE)
    );
}

#[test]
fn german_card_is_disabled_even_with_voice() {
    assert_eq!(
        read_aloud_reason(Some("de"), &installed()),
        Some(MESSAGE_ENGLISH_ONLY)
    );
}

#[test]
fn unset_language_is_disabled_even_with_voice() {
    assert_eq!(
        read_aloud_reason(None, &installed()),
        Some("Read aloud is English only for now")
    );
}

#[test]
fn language_is_checked_before_the_voice() {
    assert_eq!(
        read_aloud_reason(None, &missing()),
        Some(MESSAGE_ENGLISH_ONLY)
    );
}
