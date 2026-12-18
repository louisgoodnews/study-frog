//! Plain-text Markdown and wikilink stripping helpers for Match mode tiles.
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

use crate::content::unescape_newlines;

/// Replaces wikilinks in the text with their visible label.
fn replace_wikilinks(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("[[") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            out.push_str("[[");
            rest = after;
            continue;
        };
        let inner = &after[..end];
        let shown = inner.split_once('|').map_or(inner, |(_, alias)| alias);
        out.push_str(shown.trim());
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Parses a Markdown link opening at the given offset, returning its label and end offset.
fn try_md_link(input: &str, open: usize) -> Option<(&str, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(open) != Some(&b'[') {
        return None;
    }
    let close_rel = input[open + 1..].find("](")?;
    let label_end = open + 1 + close_rel;
    let url_start = label_end + 2;
    let paren_rel = input[url_start..].find(')')?;
    Some((&input[open + 1..label_end], url_start + paren_rel + 1))
}

/// Replaces Markdown links in the text with their visible label.
fn replace_md_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let is_img = bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[';
        let open = if is_img { i + 1 } else { i };
        if let Some((label, next_idx)) = try_md_link(input, open) {
            out.push_str(label);
            i = next_idx;
            continue;
        }
        let ch = input[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Adds one line to the cleaned text, skipping code fence lines.
fn push_clean_line(cleaned: &mut String, raw_line: &str) {
    let mut line = raw_line.trim();
    if line.starts_with("```") {
        return;
    }
    line = line.trim_start_matches(['#', '>', ' ']);
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        line = rest.trim_start();
    }
    if line.is_empty() {
        return;
    }
    if !cleaned.is_empty() {
        cleaned.push(' ');
    }
    for ch in line.chars() {
        if !matches!(ch, '*' | '_' | '`' | '~') {
            cleaned.push(ch);
        }
    }
}

/// Strip common Markdown syntax into clean, single-spaced plain text suitable for Match tiles.
pub fn strip_markdown(text: &str) -> String {
    let unescaped = unescape_newlines(text);
    let no_wiki = replace_wikilinks(&unescaped);
    let no_links = replace_md_links(&no_wiki);
    let mut cleaned = String::with_capacity(no_links.len());
    for raw_line in no_links.lines() {
        push_clean_line(&mut cleaned, raw_line);
    }
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}
