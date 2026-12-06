//! Syntax highlighting for fenced code blocks: a small tokenizer driven by a table per language
//! ([`crate::highlight_langs`]). It knows five kinds of token, runs once when the text is parsed and never fails;
//! an unknown or missing language gives no tokens, so the code is drawn plain.
//!
//! Build or buy (P10): `syntect` brings hundreds of grammars, a regex engine and large data files; for eleven
//! languages and five kinds of token a table-driven scanner is a few hundred lines, starts instantly and adds no
//! dependency, so it is built here.

use crate::highlight_generic::{generic, string_len, until};
use crate::highlight_langs::{Flavour, Lang, lang_of};

/// What a stretch of code is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Anything else.
    Plain,
    /// A keyword, a tag or a section header.
    Keyword,
    /// A string.
    String,
    /// A comment.
    Comment,
    /// A number.
    Number,
}

/// A stretch of code of one kind: its length in bytes. The tokens cover the whole text in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    /// The kind.
    pub kind: Kind,
    /// Length in bytes.
    pub len: usize,
}

/// The state of one scan: the language, the code, the tokens so far and whether a tag is open.
pub(crate) struct Scan<'a> {
    pub(crate) lang: &'a Lang,
    pub(crate) code: &'a str,
    pub(crate) tokens: Vec<Token>,
    pub(crate) in_tag: bool,
}
/// Append a token of `kind` and `len` bytes, merging it into the previous token of the same kind.
fn push(s: &mut Scan, kind: Kind, len: usize) {
    match s.tokens.last_mut() {
        Some(last) if last.kind == kind => last.len += len,
        _ => s.tokens.push(Token { kind, len }),
    }
}

/// Whether byte `i` starts a line.
fn at_line_start(s: &Scan, i: usize) -> bool {
    i == 0 || s.code.as_bytes()[i - 1] == b'\n'
}

/// The kind and length of the token at byte `i`.
fn next(s: &mut Scan, i: usize) -> (Kind, usize) {
    let rest = &s.code[i..];
    let lang = s.lang;
    match lang.flavour {
        Flavour::Table if i == 0 => return (Kind::Keyword, until(rest, &['\n'])),
        Flavour::Sections if at_line_start(s, i) && rest.trim_start().starts_with('[') => {
            return (Kind::Keyword, until(rest, &['\n']));
        }
        Flavour::Markup => return markup(s, rest),
        _ => {}
    }
    generic(s, rest, i)
}

/// The kind and length of the token at `rest` in a markup language (tags, block comments and text).
fn markup(s: &mut Scan, rest: &str) -> (Kind, usize) {
    let quoted = rest.starts_with(['"', '\'']);
    if s.in_tag {
        return match rest.chars().next() {
            Some('>') => {
                s.in_tag = false;
                (Kind::Keyword, 1)
            }
            _ if quoted => (Kind::String, string_len(rest)),
            _ => (Kind::Keyword, until(rest, &['"', '\'', '>']).max(1)),
        };
    }
    if let Some((open, close)) = s.lang.block_comment
        && rest.starts_with(open)
    {
        let end = rest.find(close).map_or(rest.len(), |i| i + close.len());
        return (Kind::Comment, end);
    }
    let mut chars = rest.chars();
    let tag = chars.next() == Some('<')
        && chars
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '/' || c == '!');
    if tag {
        s.in_tag = true;
        let name = rest[1..]
            .find(|c: char| c.is_whitespace() || c == '>')
            .unwrap_or(rest.len() - 1);
        return (Kind::Keyword, 1 + name);
    }
    let first = rest.chars().next().map_or(0, char::len_utf8);
    (Kind::Plain, first + until(&rest[first..], &['<']))
}
/// The tokens of `code` in the language `info` names (the first word of a code fence). Empty when the language is
/// unknown, so the caller draws the code plain.
pub fn highlight(info: &str, code: &str) -> Vec<Token> {
    let Some(lang) = lang_of(info) else {
        return Vec::new();
    };
    let mut scan = Scan {
        lang,
        code,
        tokens: Vec::new(),
        in_tag: false,
    };
    let mut i = 0;
    while i < code.len() {
        let (kind, len) = next(&mut scan, i);
        let len = len.max(1);
        let len = (i + len..=code.len())
            .find(|e| code.is_char_boundary(*e))
            .map_or(code.len() - i, |e| e - i);
        push(&mut scan, kind, len);
        i += len;
    }
    scan.tokens
}
