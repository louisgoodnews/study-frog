use super::*;

/// Split target into (path_part, extra_part) preserving `#anchor` and `"title"`.
pub(super) fn split_target_extras(target: &str) -> (&str, &str) {
    let mut end = target.len();
    if let Some(idx) = target.find(['"', '\'']) {
        end = idx;
    }
    let before_quote = target[..end].trim_end();
    if let Some(hash_idx) = before_quote.find('#') {
        (&before_quote[..hash_idx], &target[hash_idx..])
    } else {
        (before_quote, &target[before_quote.len()..])
    }
}

/// Match target against moved file mappings, returning the rewritten target if matched.
pub(super) fn match_and_replace_target(
    base_dir: &str,
    target: &str,
    mappings: &[(String, String)],
) -> Option<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (path_part, extra) = split_target_extras(trimmed);
    for (old_path, new_path) in mappings {
        if path_part == old_path {
            return Some(format!("{new_path}{extra}"));
        }
        if path_part.starts_with(&format!("{old_path}/")) {
            let sub = &path_part[old_path.len() + 1..];
            return Some(format!("{new_path}/{sub}{extra}"));
        }
    }
    if let Some(norm) = normalize_segments(base_dir, path_part) {
        for (old_path, new_path) in mappings {
            if norm == *old_path {
                return Some(format!("{new_path}{extra}"));
            }
            if norm.starts_with(&format!("{old_path}/")) {
                let sub = &norm[old_path.len() + 1..];
                return Some(format!("{new_path}/{sub}{extra}"));
            }
        }
    }
    None
}

/// Find end of a code span started at `i`.
pub(super) fn code_span_end(bytes: &[u8], i: usize) -> Option<usize> {
    let open = bytes[i..].iter().take_while(|b| **b == b'`').count();
    let mut j = i + open;
    while j < bytes.len() {
        let run = bytes[j..].iter().take_while(|b| **b == b'`').count();
        if run == open {
            return Some(j + run);
        }
        j += run.max(1);
    }
    None
}

/// Rewrite link targets on a single markdown line outside code spans.
pub(super) fn rewrite_line(
    base_dir: &str,
    line: &str,
    mappings: &[(String, String)],
) -> (String, bool) {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let mut changed = false;

    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next_ch = line[i + 1..].chars().next().unwrap_or(' ');
            out.push('\\');
            out.push(next_ch);
            i += 1 + next_ch.len_utf8();
            continue;
        }
        if bytes[i] == b'`'
            && let Some(end) = code_span_end(bytes, i)
        {
            out.push_str(&line[i..end]);
            i = end;
            continue;
        }
        if bytes[i..].starts_with(b"![[")
            && let Some(end_idx) = line[i + 3..].find("]]")
        {
            let inner = &line[i + 3..i + 3 + end_idx];
            if let Some(replacement) = match_and_replace_target(base_dir, inner, mappings) {
                out.push_str("![[");
                out.push_str(&replacement);
                out.push_str("]]");
                i = i + 3 + end_idx + 2;
                changed = true;
                continue;
            }
        }
        if bytes[i..].starts_with(b"[[")
            && let Some(end_idx) = line[i + 2..].find("]]")
        {
            out.push_str(&line[i..i + 2 + end_idx + 2]);
            i = i + 2 + end_idx + 2;
            continue;
        }
        let is_img = bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[';
        let start_bracket = if is_img { i + 1 } else { i };
        if bytes[start_bracket] == b'['
            && let Some((close_b, close_p)) = find_bracket_paren(line, start_bracket)
        {
            let target = &line[close_b + 2..close_p];
            if let Some(replacement) = match_and_replace_target(base_dir, target, mappings) {
                out.push_str(&line[i..close_b + 2]);
                out.push_str(&replacement);
                out.push(')');
                i = close_p + 1;
                changed = true;
                continue;
            }
        }
        let ch = line[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    (out, changed)
}
