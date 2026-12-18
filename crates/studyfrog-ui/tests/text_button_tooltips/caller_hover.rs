use super::*;

/// Marks a button whose text is set by its caller, which explains it (a shared helper).
pub(super) const CALLER_HOVER: &str = "hover: from the caller";

/// Words that make a hover text (in a call's chain).
pub(super) const HOVER: [&str; 3] = ["on_hover_text", "tips::", "on_hover_ui"];

/// Calls that draw a text button. Definitions (`fn primary_button(`) are not calls.
pub(super) const CALLS: [&str; 8] = [
    ".button(",
    ".menu_button(",
    "primary_button(",
    "quiet_button(",
    "Button::new(",
    "Button::selectable(",
    ".small_button(",
    ".link(",
];

pub(super) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The index just after the string literal that starts at `i` (a `"`).
pub(super) fn after_string(b: &[u8], mut i: usize) -> usize {
    i += 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    b.len()
}

/// The index of the `)` that closes the `(` at `open`, skipping string literals.
pub(super) fn close_of(b: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = after_string(b, i);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    b.len().saturating_sub(1)
}

/// The index after a call's `)` and any `.method(...)` calls chained on it.
pub(super) fn chain_end(b: &[u8], close: usize) -> usize {
    let mut j = close + 1;
    loop {
        let mut k = j;
        while k < b.len() && b[k].is_ascii_whitespace() {
            k += 1;
        }
        if k >= b.len() || b[k] != b'.' {
            return j;
        }
        let mut m = k + 1;
        while m < b.len() && (b[m].is_ascii_alphanumeric() || b[m] == b'_') {
            m += 1;
        }
        if m == k + 1 {
            return j;
        }
        let mut p = m;
        while p < b.len() && (b[p] == b' ' || b[p] == b'\t') {
            p += 1;
        }
        j = if p < b.len() && b[p] == b'(' {
            close_of(b, p) + 1
        } else {
            m
        };
    }
}

/// The index of the unmatched `(` before `at`, if there is one.
pub(super) fn enclosing_open(b: &[u8], at: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = at;
    while i > 0 {
        i -= 1;
        match b[i] {
            b')' => depth += 1,
            b'(' => {
                if depth == 0 {
                    return Some(i);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    None
}

/// The name bound by the `let [mut] NAME =` that holds the call at `at`, if there is one.
pub(super) fn bound_name(text: &str, at: usize) -> Option<String> {
    let back = text[..at].rfind("let ")?;
    let mut rest = text[back + 4..].trim_start();
    if let Some(r) = rest.strip_prefix("mut ") {
        rest = r.trim_start();
    }
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    let after = rest[name.len()..].trim_start();
    (!name.is_empty() && after.starts_with('=') && !after.starts_with("==")).then_some(name)
}
