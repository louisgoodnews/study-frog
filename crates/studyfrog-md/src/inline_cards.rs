//! Inline flashcards in markdown notes (TASK-0269, STORY-0161).
//!
//! Scans markdown documents for `Term :: Definition` and reversed `Term ::: Definition`
//! delimiters outside of code blocks and code fences, tracking 1-based line numbers.
//! Pure functions, zero inherent impls (P1).

use crate::inline_line::parse_line;

/// An inline flashcard parsed from note text.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InlineCard {
    /// Prompt or front of the card.
    pub term: String,
    /// Answer or back of the card.
    pub definition: String,
    /// 1-based line number in source markdown.
    pub line_number: usize,
    /// The unparsed source line.
    pub raw: String,
}

/// Whether `line` is part of a fence or a math block (or opens or closes one), so it is not scanned.
fn check_fence(line: &str, fenced: &mut bool, math: &mut bool) -> bool {
    let t = line.trim_start();
    if t.starts_with("```") || t.starts_with("~~~") {
        *fenced = !*fenced;
        return true;
    }
    if *fenced {
        return true;
    }
    if let Some(rest) = t.strip_prefix("$$") {
        if !rest.contains("$$") {
            *math = !*math;
        }
        return true;
    }
    *math
}

/// Scans markdown text line by line for inline card delimiters.
pub fn scan_inline_cards(markdown: &str) -> Vec<InlineCard> {
    let mut cards = Vec::new();
    let (mut fenced, mut math) = (false, false);

    for (idx, line) in markdown.lines().enumerate() {
        if check_fence(line, &mut fenced, &mut math) {
            continue;
        }
        let line_number = idx + 1;
        if let Some(parsed) = parse_line(line) {
            let raw = line.to_owned();
            cards.push(InlineCard {
                term: parsed.term.clone(),
                definition: parsed.def.clone(),
                line_number,
                raw: raw.clone(),
            });
            if parsed.reversed {
                cards.push(InlineCard {
                    term: parsed.def,
                    definition: parsed.term,
                    line_number,
                    raw,
                });
            }
        }
    }
    cards
}

/// Returns true if markdown contains at least one inline card.
pub fn contains_inline_cards(markdown: &str) -> bool {
    let (mut fenced, mut math) = (false, false);
    for line in markdown.lines() {
        if check_fence(line, &mut fenced, &mut math) {
            continue;
        }
        if parse_line(line).is_some() {
            return true;
        }
    }
    false
}

/// Strips inline card delimiters (`::` and `:::`) from markdown, replacing them with `: `.
pub fn strip_inline_card_markers(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let (mut fenced, mut math) = (false, false);

    for line in markdown.split_inclusive('\n') {
        if check_fence(line, &mut fenced, &mut math) {
            out.push_str(line);
            continue;
        }
        let line_no_nl = line.trim_end_matches(['\r', '\n']);
        let nl = &line[line_no_nl.len()..];
        if let Some(parsed) = parse_line(line_no_nl) {
            let (s, e) = parsed.span;
            out.push_str(&line_no_nl[..s]);
            out.push_str(": ");
            out.push_str(line_no_nl[e..].trim_start());
            out.push_str(nl);
        } else {
            out.push_str(line);
        }
    }
    out
}
