//! The layout of blank prompt text (EPIC-095 R2): line endings, blank lines and a code fence left open. This is not a
//! Markdown re-render; inline syntax is kept as typed, and running the function twice changes nothing.

use studyfrog_md::codeblock::{FenceState, advance_fence};

/// The text with its layout made valid. Line endings become `\n`; blank lines at the start and end are removed, and a
/// run of blank lines outside a code block becomes one; a code fence still open at the end is closed. A non-empty
/// result ends with one newline; the empty text stays empty.
pub fn normalise_blank(text: &str) -> String {
    let unified = text.replace("\r\n", "\n").replace('\r', "\n");
    // Each kept line, with whether it is a blank line outside a code block.
    let mut lines: Vec<(&str, bool)> = Vec::new();
    let mut state: FenceState = None;
    for line in unified.lines() {
        let (next, in_code) = advance_fence(state, line);
        state = next;
        let blank = !in_code && line.trim().is_empty();
        let after_blank = lines.last().is_some_and(|(_, was_blank)| *was_blank);
        if blank && (lines.is_empty() || after_blank) {
            continue;
        }
        lines.push((line, blank));
    }
    while lines.last().is_some_and(|(_, blank)| *blank) {
        lines.pop();
    }
    let mut out = String::with_capacity(unified.len() + 4);
    for (line, _) in &lines {
        out.push_str(line);
        out.push('\n');
    }
    if let Some((marker, run)) = state {
        out.push_str(&char::from(marker).to_string().repeat(run));
        out.push('\n');
    }
    out
}
