//! Row splitting under RFC 4180: quoted fields, doubled quotes, line breaks inside quotes, and `#` comments.

/// One parsed row, with the line it starts on.
pub(super) struct RawRow {
    /// Line number where the row starts (1-based).
    pub(super) line: usize,
    /// The row's cells, in order.
    pub(super) fields: Vec<String>,
}

/// Split text into rows on `delimiter`, or report the line of an unclosed quote.
pub(super) fn parse_rows(text: &str, delimiter: char) -> Result<Vec<RawRow>, String> {
    let (mut rows, mut chars) = (Vec::new(), text.chars().peekable());
    let (mut line, mut start_line) = (1usize, 1usize);
    let (mut in_q, mut in_comment, mut quoted) = (false, false, false);
    let (mut field, mut row, mut at_start) = (String::new(), Vec::new(), true);

    let flush = |rows: &mut Vec<RawRow>, row: &mut Vec<String>, field: &mut String, quoted, sl| {
        if !row.is_empty() || !field.trim().is_empty() || quoted {
            row.push(std::mem::take(field));
            rows.push(RawRow {
                line: sl,
                fields: std::mem::take(row),
            });
        }
        field.clear();
    };
    while let Some(c) = chars.next() {
        let is_nl = c == '\n'
            || (c == '\r' && {
                chars.next_if_eq(&'\n');
                true
            });
        if in_comment {
            if is_nl {
                (line, in_comment, at_start, start_line) = (line + 1, false, true, line + 1);
            }
        } else if !in_q && at_start && c == '#' {
            in_comment = true;
        } else if in_q {
            if c == '"' && chars.next_if_eq(&'"').is_some() {
                field.push('"');
            } else if c == '"' {
                in_q = false;
            } else if is_nl {
                line += 1;
                field.push('\n');
            } else {
                field.push(c);
            }
        } else if c == '"' && field.trim().is_empty() && !quoted {
            (in_q, quoted) = (true, true);
            field.clear();
        } else if c == delimiter {
            row.push(std::mem::take(&mut field));
            (quoted, at_start) = (false, false);
        } else if is_nl {
            line += 1;
            flush(&mut rows, &mut row, &mut field, quoted, start_line);
            (at_start, quoted, start_line) = (true, false, line);
        } else {
            field.push(c);
            at_start = false;
        }
    }
    if in_q {
        return Err(format!("line {start_line}: unclosed quote"));
    }
    flush(&mut rows, &mut row, &mut field, quoted, start_line);
    Ok(rows)
}
