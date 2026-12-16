//! Line prefixes: add or remove a list or quote marker on each line the selection touches.

use super::Edited;
use super::inline::clamp;

/// Where the lines touched by the selection start.
fn line_starts(chars: &[char], (a, b): (usize, usize)) -> Vec<usize> {
    let first = chars[..a]
        .iter()
        .rposition(|c| *c == '\n')
        .map_or(0, |i| i + 1);
    let mut starts = vec![first];
    for (i, c) in chars.iter().enumerate().take(b).skip(first) {
        if *c == '\n' && i + 1 < b {
            starts.push(i + 1);
        }
    }
    starts
}

/// The length of the list or quote marker the line at `start` already has.
fn marker_len(chars: &[char], start: usize, prefix: &str, numbered: bool) -> Option<usize> {
    let line: String = chars[start..].iter().take_while(|c| **c != '\n').collect();
    if numbered {
        let digits = line.chars().take_while(char::is_ascii_digit).count();
        (digits > 0 && line[digits..].starts_with(". ")).then_some(digits + 2)
    } else {
        line.starts_with(prefix).then(|| prefix.chars().count())
    }
}

/// Add the marker to every line the selection touches, or remove it when all of them have it.
pub(super) fn prefix_lines(
    chars: &[char],
    sel: (usize, usize),
    prefix: &str,
    numbered: bool,
) -> Edited {
    let (a, b) = clamp(chars, sel);
    let starts = line_starts(chars, (a, b));
    let existing: Vec<Option<usize>> = starts
        .iter()
        .map(|s| marker_len(chars, *s, prefix, numbered))
        .collect();
    let remove = existing.iter().all(Option::is_some);
    let mut out = String::new();
    let mut cursor = 0;
    let mut deltas: Vec<(usize, isize)> = Vec::new();
    for (n, s) in starts.iter().enumerate() {
        out.extend(&chars[cursor..*s]);
        cursor = *s;
        match (remove, existing[n]) {
            (true, Some(len)) => {
                cursor += len;
                deltas.push((*s, -(len as isize)));
            }
            (false, None) => {
                let marker = if numbered {
                    format!("{}. ", n + 1)
                } else {
                    prefix.to_owned()
                };
                deltas.push((*s, marker.chars().count() as isize));
                out.push_str(&marker);
            }
            _ => {}
        }
    }
    out.extend(&chars[cursor..]);
    let moved = |p: usize| {
        let shift: isize = deltas.iter().filter(|(s, _)| *s <= p).map(|(_, d)| d).sum();
        usize::try_from(p as isize + shift).unwrap_or(0)
    };
    (out, (moved(a), moved(b)))
}
