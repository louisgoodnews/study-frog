//! Colouring for the editor: which kind each piece of a script's text is, from its tokens.

use std::ops::Range;

use crate::editor::BUILTINS;
use crate::lexer::tokenize;
use crate::token::Token;

/// What a piece of the text is, for its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A reserved word.
    Keyword,
    /// A built-in function's name.
    Builtin,
    /// A string literal.
    Text,
    /// A number or a duration.
    Number,
    /// A `#` comment, to the end of its line.
    Comment,
    /// An operator or punctuation.
    Operator,
    /// Anything else (names of the script's own, whitespace).
    Plain,
}

/// The coloured pieces of `src`, in order, covering the whole text. A text that does not lex is all `Plain`.
pub fn highlight(src: &str) -> Vec<(Range<usize>, Part)> {
    let Ok(tokens) = tokenize(src) else {
        return vec![(0..src.len(), Part::Plain)];
    };
    let mut out = Vec::new();
    let mut at = 0;
    for t in &tokens {
        let (start, end) = (t.span.start.min(src.len()), t.span.end.min(src.len()));
        if start > at {
            gap(src, at, start, &mut out);
        }
        if end > start {
            out.push((start..end, part_of(&t.token)));
        }
        at = at.max(end);
    }
    if at < src.len() {
        gap(src, at, src.len(), &mut out);
    }
    out
}

/// Between two tokens there is whitespace, and maybe a comment (which runs to the line's end).
fn gap(src: &str, from: usize, to: usize, out: &mut Vec<(Range<usize>, Part)>) {
    let text = &src[from..to];
    match text.find('#') {
        Some(hash) => {
            let at = from + hash;
            if at > from {
                out.push((from..at, Part::Plain));
            }
            let end = src[at..]
                .find('\n')
                .map_or(src.len(), |n| at + n)
                .min(to.max(at));
            out.push((at..end, Part::Comment));
            if end < to {
                out.push((end..to, Part::Plain));
            }
        }
        None => out.push((from..to, Part::Plain)),
    }
}

/// The colour kind of one token.
fn part_of(t: &Token) -> Part {
    match t {
        Token::Ident(name) if BUILTINS.contains(&name.as_str()) => Part::Builtin,
        Token::Ident(_) => Part::Plain,
        Token::Str(_) | Token::FormatStr(_) => Part::Text,
        Token::Int(_) | Token::Float(_) | Token::DurationSecs(_) => Part::Number,
        Token::Newline => Part::Plain,
        Token::From
        | Token::Stack
        | Token::Where
        | Token::Type
        | Token::Set
        | Token::Tag
        | Token::Untag
        | Token::Sort
        | Token::Limit
        | Token::Select
        | Token::Export
        | Token::If
        | Token::Elif
        | Token::Else
        | Token::For
        | Token::In
        | Token::Def
        | Token::Return
        | Token::And
        | Token::Or
        | Token::Not
        | Token::True
        | Token::False
        | Token::Null => Part::Keyword,
        Token::Eof => Part::Plain,
        _ => Part::Operator,
    }
}
