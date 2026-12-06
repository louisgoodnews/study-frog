//! The typed search of the library (`docs/specs/query.md`): the syntax tree and the errors. Parsing is in
//! [`crate::query_parse`], evaluation in [`crate::query_eval`].

mod field;
mod tree;
mod value;

pub use field::Field;
pub use tree::{Cond, Order, Query, QueryError};
pub use value::{DateUnit, DateVal, Op, Val};

/// Longest query accepted, in characters.
pub const MAX_QUERY_CHARS: usize = 2000;
/// Deepest nesting of parentheses accepted.
pub const MAX_DEPTH: usize = 20;
/// Most `ORDER BY` keys accepted.
pub const MAX_ORDER_KEYS: usize = 3;
