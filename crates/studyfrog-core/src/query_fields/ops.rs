//! The operators: their symbols, and which of them each field takes.

use crate::query::{Field, Op};

/// The symbol of an operator.
pub fn op_symbol(op: Op) -> &'static str {
    match op {
        Op::Eq => "=",
        Op::Ne => "!=",
        Op::Lt => "<",
        Op::Le => "<=",
        Op::Gt => ">",
        Op::Ge => ">=",
        Op::Contains => "~",
        Op::NotContains => "!~",
    }
}

/// The operators of equality-only fields.
const EQUALITY: [Op; 2] = [Op::Eq, Op::Ne];
/// The operators of text fields.
const TEXTUAL: [Op; 4] = [Op::Eq, Op::Ne, Op::Contains, Op::NotContains];
/// The operators of ordered fields.
const ORDERED: [Op; 6] = [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge];

/// The operators a field takes (not counting `IN` and `IS EMPTY`).
pub fn ops_allowed(f: Field) -> &'static [Op] {
    match f {
        Field::Text => &[Op::Contains, Op::NotContains],
        Field::Title | Field::Path | Field::Key => &TEXTUAL,
        Field::Type
        | Field::Status
        | Field::Stack
        | Field::Subject
        | Field::Teacher
        | Field::Tag => &EQUALITY,
        _ => &ORDERED,
    }
}
