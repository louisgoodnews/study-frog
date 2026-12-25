//! The language rule of read-aloud (STORY-0272, DEC-0045): only a card whose `language` front-matter key is English is
//! read with the English voice. An unset or other language disables the control. The text is never guessed from its
//! words.

use crate::model::ModelState;
use crate::read_fault::{ReadFault, english_only_fault};
use crate::read_state::{disabled_fault, disabled_reason};

/// Shown in place of the control when the item's language is not English (or is not set).
pub const MESSAGE_ENGLISH_ONLY: &str = "Read aloud is English only for now";

/// Whether a `language` value names English: `en`, `en-GB`, `en_US` or `English`, in any case. An absent value is
/// not English.
pub fn is_english(language: Option<&str>) -> bool {
    let Some(value) = language.map(|v| v.trim().to_ascii_lowercase()) else {
        return false;
    };
    value == "english" || value == "en" || value.starts_with("en-") || value.starts_with("en_")
}

/// The reason the read-aloud control is disabled for an item, or `None` when it can be used. The language is checked
/// first: a German or unset item gets the English-only message whether or not the voice is installed.
pub fn read_aloud_reason(language: Option<&str>, voice: &ModelState) -> Option<&'static str> {
    if !is_english(language) {
        return Some(MESSAGE_ENGLISH_ONLY);
    }
    disabled_reason(voice)
}

/// The fault disabling the read-aloud control for an item, or `None` when it can be used. The language is checked
/// first: a German or unset item gets `speech-read-english-only` whether or not the voice is installed.
pub fn read_aloud_fault(language: Option<&str>, voice: &ModelState) -> Option<ReadFault> {
    if !is_english(language) {
        return Some(english_only_fault());
    }
    disabled_fault(voice)
}
