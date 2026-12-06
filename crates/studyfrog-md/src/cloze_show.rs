//! What a run shows of a text with cloze gaps: masked, revealed, previewed or blanked.

use crate::cloze::{ClozeSpan, cloze_spans};
use crate::hue::{Hue, span_open};

/// `text` with each gap replaced by what `show` makes of it.
fn replace(text: &str, show: impl Fn(&ClozeSpan) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for span in cloze_spans(text) {
        out.push_str(&text[last..span.range.0]);
        out.push_str(&show(&span));
        last = span.range.1;
    }
    out.push_str(&text[last..]);
    out
}

/// What a run shows before the answer: the gaps of `active` as `[...]` (or `[hint]`), set off as
/// code, the other gaps as their words.
pub fn mask_cloze(text: &str, active: u8) -> String {
    replace(text, |s| {
        if s.index != active {
            return s.answer.clone();
        }
        let gap = format!("[{}]", s.hint.as_deref().unwrap_or("..."));
        if s.fenced { gap } else { format!("`{gap}`") }
    })
}

/// What a run shows after the answer: the words of `active` in bold and green, the others plain.
pub fn reveal_cloze(text: &str, active: u8) -> String {
    replace(text, |s| highlight(s, s.index == active))
}

/// Every gap shown with its words highlighted (the editor's preview).
pub fn preview_cloze(text: &str) -> String {
    replace(text, |s| highlight(s, true))
}

/// The gap's words in bold green when `on` (plain when the gap is off or fenced).
fn highlight(s: &ClozeSpan, on: bool) -> String {
    if !on || s.fenced {
        return s.answer.clone();
    }
    format!("**{}{}</span>**", span_open(Hue::Green), s.answer.trim())
}

/// Every gap as a plain `[...]`, for a title that gives nothing away.
pub fn blank_cloze(text: &str) -> String {
    replace(text, |_| "[...]".to_owned())
}
