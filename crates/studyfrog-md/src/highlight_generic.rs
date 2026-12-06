//! Token rules shared by the table-driven languages: comments, strings, numbers, words and keywords.

use crate::highlight::{Kind, Scan};

/// Whether `c` can be part of a word.
fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// How many bytes of `rest` the text up to and excluding the first of `stops` takes, or all of it.
pub(crate) fn until(rest: &str, stops: &[char]) -> usize {
    rest.find(stops).unwrap_or(rest.len())
}

/// A string that starts with the quote at the start of `rest`: up to and including the closing quote, not past a
/// line end.
pub(crate) fn string_len(rest: &str) -> usize {
    let mut chars = rest.char_indices();
    let Some((_, quote)) = chars.next() else {
        return 0;
    };
    let mut escaped = false;
    for (i, c) in chars {
        match c {
            '\n' => return i,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return i + c.len_utf8(),
            _ => {}
        }
    }
    rest.len()
}

/// Length of a triple-quoted string at the start of `rest`, up to and including the closing quotes.
fn triple_len(rest: &str, quote: &str) -> usize {
    rest[3..].find(quote).map_or(rest.len(), |i| i + 6)
}

/// The kind and length of the token at byte `i` in a language with keyword and comment tables.
pub(crate) fn generic(s: &Scan, rest: &str, i: usize) -> (Kind, usize) {
    let lang = s.lang;
    if let Some((open, close)) = lang.block_comment
        && rest.starts_with(open)
    {
        return (
            Kind::Comment,
            rest[open.len()..]
                .find(close)
                .map_or(rest.len(), |e| e + open.len() + close.len()),
        );
    }
    if lang.line_comments.iter().any(|c| rest.starts_with(c)) {
        return (Kind::Comment, until(rest, &['\n']));
    }
    if lang.triple_quotes {
        for quote in ["\"\"\"", "'''"] {
            if rest.starts_with(quote) {
                return (Kind::String, triple_len(rest, quote));
            }
        }
    }
    let first = rest.chars().next().unwrap_or(' ');
    if lang.quotes.contains(&first) {
        return (Kind::String, string_len(rest));
    }
    let after_word = i > 0 && s.code[..i].chars().next_back().is_some_and(word_char);
    if lang.numbers && first.is_ascii_digit() && !after_word {
        let n = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_'))
            .unwrap_or(rest.len());
        return (Kind::Number, n);
    }
    if first.is_alphabetic() || first == '_' {
        let n = rest.find(|c: char| !word_char(c)).unwrap_or(rest.len());
        let kind = if lang.keywords.contains(&&rest[..n]) {
            Kind::Keyword
        } else {
            Kind::Plain
        };
        return (kind, n);
    }
    (Kind::Plain, first.len_utf8())
}
