//! The membership and emptiness conditions: `field IN (...)` and `field IS [NOT] EMPTY`.

use crate::query::{Cond, Field};
use crate::query_cursor::{Cursor, Parsed, fail, is_sym, is_word, missing_at, peek, take};
use crate::query_fields::{can_be_empty, describe_ops, field_name, takes_in};
use crate::query_lex::{Tok, Token};
use crate::query_values::value_of;

/// Read the values of `field IN (...)` after the `IN` word; `negated` for `NOT IN`.
pub(crate) fn in_list(c: &mut Cursor, field: Field, negated: bool, after: &Token) -> Parsed<Cond> {
    if !takes_in(field) {
        return fail(
            after.col,
            format!(
                "`IN` does not apply to `{}`; use {} (column {})",
                field_name(field),
                describe_ops(field),
                after.col
            ),
        );
    }
    let open = take(c);
    if !is_sym(open, "(") {
        let col = open.map_or(after.end, |t| t.col);
        return fail(col, format!("Expected `(` after IN at column {col}"));
    }
    let mut values = Vec::new();
    loop {
        let before = take(c).cloned();
        let Some(t) = before else {
            return fail(
                missing_at(c),
                format!("Expected `)` at column {}", missing_at(c)),
            );
        };
        values.push(match &t.tok {
            Tok::Sym(_) => return fail(t.col, format!("Expected a value at column {}", t.col)),
            _ => value_of(field, &t)?,
        });
        match take(c) {
            Some(n) if is_sym(Some(n), ",") => {}
            Some(n) if is_sym(Some(n), ")") => return Ok(Cond::In(field, values, negated)),
            Some(n) => return fail(n.col, format!("Expected `,` or `)` at column {}", n.col)),
            None => {
                return fail(
                    missing_at(c),
                    format!("Expected `)` at column {}", missing_at(c)),
                );
            }
        }
    }
}

/// Read the `EMPTY` word of `field IS [NOT] EMPTY`; `negated` for `IS NOT EMPTY`.
pub(crate) fn is_empty(c: &mut Cursor, field: Field, is_tok: &Token) -> Parsed<Cond> {
    let negated = is_word(peek(c), "NOT");
    c.pos += usize::from(negated);
    match take(c) {
        Some(t) if is_word(Some(t), "EMPTY") => {
            if can_be_empty(field) {
                Ok(Cond::Empty(field, negated))
            } else {
                fail(
                    is_tok.col,
                    format!(
                        "`{}` is never empty (column {})",
                        field_name(field),
                        is_tok.col
                    ),
                )
            }
        }
        other => {
            let col = other.map_or(missing_at(c), |t| t.col);
            fail(col, format!("Expected EMPTY after IS at column {col}"))
        }
    }
}
