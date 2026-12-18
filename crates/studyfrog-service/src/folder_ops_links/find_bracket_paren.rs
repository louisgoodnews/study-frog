use super::*;

/// Find matching `]` followed immediately by `(` and its matching `)`.
pub(super) fn find_bracket_paren(line: &str, open_b: usize) -> Option<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut depth = 0;
    let mut close_b = None;
    let mut j = open_b;
    while j < bytes.len() {
        if bytes[j] == b'[' {
            depth += 1;
        } else if bytes[j] == b']' {
            depth -= 1;
            if depth == 0 {
                close_b = Some(j);
                break;
            }
        }
        j += 1;
    }
    let b_idx = close_b?;
    if b_idx + 1 >= bytes.len() || bytes[b_idx + 1] != b'(' {
        return None;
    }
    let mut p_depth = 0;
    let mut k = b_idx + 1;
    while k < bytes.len() {
        if bytes[k] == b'(' {
            p_depth += 1;
        } else if bytes[k] == b')' {
            p_depth -= 1;
            if p_depth == 0 {
                return Some((b_idx, k));
            }
        }
        k += 1;
    }
    None
}

/// Rewrite all links and picture references in `text` pointing to `mappings`.
pub fn rewrite_markdown_links(
    base_dir: &str,
    text: &str,
    mappings: &[(String, String)],
) -> (String, bool) {
    if mappings.is_empty() {
        return (text.to_owned(), false);
    }
    let mut out_lines = Vec::new();
    let mut state: FenceState = None;
    let mut any_changed = false;

    for line in text.lines() {
        let (next, in_code) = advance_fence(state, line);
        state = next;
        if in_code {
            out_lines.push(line.to_owned());
        } else {
            let (new_line, ch) = rewrite_line(base_dir, line, mappings);
            if ch {
                any_changed = true;
            }
            out_lines.push(new_line);
        }
    }
    let mut result = out_lines.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    (result, any_changed)
}
