//! One line of a note: its `Term :: Definition` (or `Term ::: Definition`) split at the delimiter.

/// One line split at its delimiter: the term, the definition, whether it was reversed and the delimiter span.
pub(crate) struct ParsedLine {
    pub(crate) term: String,
    pub(crate) def: String,
    pub(crate) reversed: bool,
    pub(crate) span: (usize, usize),
}

/// Masks inline backtick code spans with spaces of identical byte length.
fn mask_inline_code(line: &str) -> String {
    let mut bytes = line.as_bytes().to_vec();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            let len = i - start;
            let seq = &line.as_bytes()[start..i];
            if let Some(off) = line.as_bytes()[i..].windows(len).position(|w| w == seq) {
                let end = i + off + len;
                for b in &mut bytes[start..end] {
                    *b = b' ';
                }
                i = end;
            }
        } else {
            i += 1;
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| line.to_owned())
}

/// Strips list bullet markers (`- `, `* `, `+ `, or numbered lists `1. `, `1) `).
fn strip_bullet(s: &str) -> &str {
    let trimmed = s.trim_start();
    for bullet in &["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(bullet) {
            return rest.trim_start();
        }
    }
    if let Some(pos) = trimmed.find(['.', ')'])
        && pos > 0
        && trimmed[..pos].chars().all(|c| c.is_ascii_digit())
    {
        let after = &trimmed[pos + 1..];
        if after.starts_with(' ') {
            return after.trim_start();
        }
    }
    trimmed
}

/// Finds the delimiter pattern in masked text, avoiding adjacent colons.
fn find_delim_pat(masked: &str, pat: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    let n = pat.len();
    while let Some(rel) = masked[from..].find(pat) {
        let idx = from + rel;
        let prev = idx > 0 && masked.as_bytes()[idx - 1] == b':';
        let next = masked.as_bytes().get(idx + n) == Some(&b':');
        if prev || next {
            from = idx + n;
            continue;
        }
        let b_sp = idx > 0 && masked.as_bytes()[idx - 1] == b' ';
        let a_sp = masked.as_bytes().get(idx + n) == Some(&b' ');
        if b_sp || a_sp {
            let s = if b_sp { idx - 1 } else { idx };
            let e = if a_sp { idx + n + 1 } else { idx + n };
            return Some((s, e));
        }
        from = idx + n;
    }
    None
}

/// Delimiter match info: (start_idx, end_idx, reversed).
fn find_delimiter(masked: &str) -> Option<(usize, usize, bool)> {
    if let Some((s, e)) = find_delim_pat(masked, ":::") {
        return Some((s, e, true));
    }
    find_delim_pat(masked, "::").map(|(s, e)| (s, e, false))
}

/// Parses a line into term, definition, reversed flag, and delimiter byte span.
pub(crate) fn parse_line(line: &str) -> Option<ParsedLine> {
    let t = line.trim();
    if (t.starts_with('|') && t.ends_with('|')) || t.starts_with('#') {
        return None;
    }
    let masked = mask_inline_code(line);
    let (d_start, d_end, reversed) = find_delimiter(&masked)?;
    let term = strip_bullet(&line[..d_start]).trim().to_owned();
    let def = line[d_end..].trim().to_owned();
    if term.is_empty() || def.is_empty() {
        return None;
    }
    Some(ParsedLine {
        term,
        def,
        reversed,
        span: (d_start, d_end),
    })
}
