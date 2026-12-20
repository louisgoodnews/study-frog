//! The optional hint of a card or question (STORY-0326), kept as a Markdown block in the extra block.
//!
//! ```yaml
//! hint: |-
//!   Think about the sign of the slope.
//! ```

use crate::doc::{Doc, RawEntry};

/// The front-matter key for a hint.
pub const HINT_FIELD: &str = "hint";

/// The key as it is written: one `hint` field holding the Markdown text.
#[derive(serde::Serialize, serde::Deserialize)]
struct RawHint {
    hint: String,
}

/// The extra-block entries of a document, whichever kind of document it is.
fn entries(doc: &Doc) -> &[RawEntry] {
    match doc {
        Doc::Stack(d) => &d.extra,
        Doc::Note(d) => &d.extra,
        Doc::Card(d) => &d.extra,
        Doc::Question(d) => &d.extra,
        Doc::Diary(d) => &d.extra,
    }
}

/// Mutable access to the extra-block entries of a document, for editing its hint.
fn entries_mut(doc: &mut Doc) -> &mut Vec<RawEntry> {
    match doc {
        Doc::Stack(d) => &mut d.extra,
        Doc::Note(d) => &mut d.extra,
        Doc::Card(d) => &mut d.extra,
        Doc::Question(d) => &mut d.extra,
        Doc::Diary(d) => &mut d.extra,
    }
}

/// The hint of a document; empty when it has none.
pub fn hint_of(doc: &Doc) -> String {
    let Some(entry) = entries(doc).iter().find(|e| e.key == HINT_FIELD) else {
        return String::new();
    };
    match serde_saphyr::from_str::<RawHint>(&entry.text) {
        Ok(raw) => raw.hint,
        Err(_) => String::new(),
    }
}

/// The document with its hint set to `hint`; a blank hint removes the field, so an unhinted file stays as it was.
pub fn with_hint(doc: &Doc, hint: &str) -> Doc {
    let mut out = doc.clone();
    let list = entries_mut(&mut out);
    list.retain(|e| e.key != HINT_FIELD);
    if !hint.trim().is_empty() {
        let raw = RawHint {
            hint: hint.to_owned(),
        };
        if let Ok(text) = serde_saphyr::to_string(&raw) {
            list.push(RawEntry {
                key: HINT_FIELD.to_owned(),
                // Stored as the parser reads it: verbatim, ending with its newline.
                text: format!("{}\n", text.trim_end()),
            });
        }
    }
    out
}
