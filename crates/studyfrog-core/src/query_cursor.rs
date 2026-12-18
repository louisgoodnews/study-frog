//! The place the parser is at in the tokens, and the small helpers it uses to look at them.

use crate::query::QueryError;
use crate::query_lex::{Tok, Token};

/// Where the parser is.
pub(crate) struct Cursor<'a> {
    pub toks: &'a [Token],
    pub pos: usize,
    pub depth: usize,
}

/// The result of parsing a part of a query, failing with a query error.
pub(crate) type Parsed<T> = Result<T, QueryError>;

/// Builds a failed parse result at a column with the given message.
pub(crate) fn fail<T>(column: usize, message: String) -> Parsed<T> {
    Err(QueryError { column, message })
}

/// The token at the cursor, without moving past it.
pub(crate) fn peek<'a>(c: &Cursor<'a>) -> Option<&'a Token> {
    c.toks.get(c.pos)
}

/// Returns the token at the cursor and moves the cursor past it.
pub(crate) fn take<'a>(c: &mut Cursor<'a>) -> Option<&'a Token> {
    let t = c.toks.get(c.pos);
    c.pos += usize::from(t.is_some());
    t
}

/// True when a token is the given keyword, ignoring case.
pub(crate) fn is_word(t: Option<&Token>, kw: &str) -> bool {
    matches!(t, Some(Token { tok: Tok::Word(w), .. }) if w.eq_ignore_ascii_case(kw))
}

/// True when a token is the given symbol.
pub(crate) fn is_sym(t: Option<&Token>, s: &str) -> bool {
    matches!(t, Some(Token { tok: Tok::Sym(x), .. }) if *x == s)
}

/// The text of a token as it is shown in an error message.
pub(crate) fn shown(t: &Token) -> String {
    match &t.tok {
        Tok::Word(w) => w.clone(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::Sym(s) => (*s).to_owned(),
    }
}

/// The column after the token before the cursor, where something is missing.
pub(crate) fn missing_at(c: &Cursor) -> usize {
    c.pos
        .checked_sub(1)
        .and_then(|i| c.toks.get(i))
        .map_or(1, |t| t.end)
}
