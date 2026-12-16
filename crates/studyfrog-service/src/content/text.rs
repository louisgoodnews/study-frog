//! Text of items as stored: literal escape sequences become line breaks, outside math spans.

/// Convert literal `\r\n` and `\n` sequences outside `$...$` math spans into newline characters.
pub fn unescape_newlines(text: &str) -> String {
    if !text.contains("\\n") && !text.contains("\\r\\n") {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_math = false;
    while let Some(c) = chars.next() {
        if c == '$' {
            in_math = !in_math;
            out.push(c);
        } else if !in_math && c == '\\' {
            if chars.next_if_eq(&'n').is_some() {
                out.push('\n');
            } else if chars.next_if_eq(&'r').is_some() {
                if chars.next_if_eq(&'\\').is_some() && chars.next_if_eq(&'n').is_some() {
                    out.push('\n');
                } else {
                    out.push_str("\\r");
                }
            } else {
                out.push('\\');
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
