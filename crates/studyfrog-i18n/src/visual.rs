//! Text for the screen in the order it is read: the Arabic letters take their contextual forms, then the bidirectional
//! algorithm puts each right-to-left run in visual order. `epaint` draws left to right and does neither step.

use unicode_bidi::{BidiInfo, Level};

use crate::shape::shape;

/// Whether the language is written right to left.
pub fn is_rtl(language: &str) -> bool {
    matches!(language, "ar" | "he" | "fa" | "ur")
}

/// The text in visual order, as a right-to-left paragraph.
pub fn visual(text: &str) -> String {
    let joined = shape(text);
    let info = BidiInfo::new(&joined, Some(Level::rtl()));
    let mut out = String::with_capacity(joined.len());
    for paragraph in &info.paragraphs {
        out.push_str(&info.reorder_line(paragraph, paragraph.range.clone()));
    }
    out
}
