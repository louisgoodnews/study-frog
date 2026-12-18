//! The parser of the query language (`docs/specs/query.md`): a hand-written recursive descent over the tokens.
//! Every error says which column it is about and what was expected.

use crate::query::{Cond, MAX_DEPTH, MAX_QUERY_CHARS, Query, QueryError};
use crate::query_cond::comparison;
use crate::query_cursor::{Cursor, Parsed, fail, is_sym, is_word, peek, shown, take};
use crate::query_lex::{Token, lex};

mod order;

use order::order_by;

/// Enters one level of bracket nesting, failing when the query nests too deeply.
fn nest(c: &mut Cursor, at: &Token) -> Parsed<()> {
    c.depth += 1;
    if c.depth > MAX_DEPTH {
        return fail(
            at.col,
            format!(
                "Too many nested conditions at column {} (the most is {MAX_DEPTH})",
                at.col
            ),
        );
    }
    Ok(())
}

/// Parses a primary condition: a bracketed group or a single comparison.
fn primary(c: &mut Cursor) -> Parsed<Cond> {
    if let Some(open) = peek(c).filter(|t| is_sym(Some(t), "(")) {
        c.pos += 1;
        nest(c, open)?;
        let inner = or(c)?;
        if !is_sym(take(c), ")") {
            return fail(
                open.col,
                format!("Missing `)` for the `(` at column {}", open.col),
            );
        }
        c.depth -= 1;
        return Ok(inner);
    }
    comparison(c)
}

/// Parses an optional NOT in front of a primary condition.
fn not(c: &mut Cursor) -> Parsed<Cond> {
    let Some(word) = peek(c).filter(|t| is_word(Some(t), "NOT")) else {
        return primary(c);
    };
    c.pos += 1;
    nest(c, word)?;
    if peek(c).is_none() {
        return fail(
            word.end,
            format!("Expected a condition after NOT at column {}", word.end),
        );
    }
    let inner = not(c)?;
    c.depth -= 1;
    Ok(Cond::Not(Box::new(inner)))
}

/// The parser of one level: the next-tighter level.
type Level = fn(&mut Cursor) -> Parsed<Cond>;

/// Parses conditions joined by a keyword, building the combined condition with the given constructor.
fn joined(
    c: &mut Cursor,
    (word, next): (&str, Level),
    build: fn(Vec<Cond>) -> Cond,
) -> Parsed<Cond> {
    let mut parts = vec![next(c)?];
    while let Some(kw) = peek(c).filter(|t| is_word(Some(t), word)) {
        c.pos += 1;
        if peek(c).is_none() {
            return fail(
                kw.end,
                format!("Expected a condition after {word} at column {}", kw.end),
            );
        }
        parts.push(next(c)?);
    }
    Ok(if parts.len() == 1 {
        parts.remove(0)
    } else {
        build(parts)
    })
}

/// Parses a chain of conditions joined by AND.
fn and(c: &mut Cursor) -> Parsed<Cond> {
    joined(c, ("AND", not), Cond::And)
}

/// Parses a chain of conditions joined by OR.
fn or(c: &mut Cursor) -> Parsed<Cond> {
    joined(c, ("OR", and), Cond::Or)
}

/// Read a query. An empty query matches every item.
pub fn parse_query(text: &str) -> Result<Query, QueryError> {
    if text.chars().count() > MAX_QUERY_CHARS {
        return fail(
            MAX_QUERY_CHARS + 1,
            format!("A query is at most {MAX_QUERY_CHARS} characters"),
        );
    }
    let toks = lex(text)?;
    let mut c = Cursor {
        toks: &toks,
        pos: 0,
        depth: 0,
    };
    let starts_with_order = is_word(peek(&c), "ORDER");
    let cond = if toks.is_empty() || starts_with_order {
        None
    } else {
        Some(or(&mut c)?)
    };
    let order = if is_word(peek(&c), "ORDER") {
        order_by(&mut c)?
    } else {
        Vec::new()
    };
    if let Some(t) = peek(&c) {
        let msg = if is_sym(Some(t), ")") {
            format!(
                "Unexpected `)` at column {}: there is no `(` to close",
                t.col
            )
        } else {
            format!(
                "Unexpected `{}` at column {}. Expected AND, OR or ORDER BY",
                shown(t),
                t.col
            )
        };
        return fail(t.col, msg);
    }
    Ok(Query { cond, order })
}
