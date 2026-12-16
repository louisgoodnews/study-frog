//! Turning the bytes of a file into text, and detecting the delimiter that splits its cells.

/// The delimiters a file may use, in the order of preference.
const DELIMITERS: [char; 4] = [',', ';', '\t', '|'];

/// The text of the bytes: UTF-8 (a leading mark removed), or Latin-1 when forced or when the bytes are not UTF-8.
pub fn decode(bytes: &[u8], latin1: Option<bool>) -> (String, bool) {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match (latin1, std::str::from_utf8(bytes)) {
        (Some(false) | None, Ok(s)) => (s.to_owned(), false),
        _ => (bytes.iter().map(|b| char::from(*b)).collect(), true),
    }
}

/// The delimiter that occurs most often in the first line; a comma when none occurs.
pub(super) fn detect_delimiter(text: &str) -> char {
    let first = text.lines().next().unwrap_or_default();
    let count = |d: char| first.matches(d).count();
    DELIMITERS
        .iter()
        .copied()
        .max_by_key(|d| (count(*d), *d == ','))
        .filter(|d| count(*d) > 0)
        .unwrap_or(',')
}
