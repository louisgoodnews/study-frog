//! Conditions, sort keys, whole queries and query errors.

use super::field::Field;
use super::value::{Op, Val};

/// A condition.
#[derive(Debug, Clone, PartialEq)]
pub enum Cond {
    /// `field op value`.
    Cmp(Field, Op, Val),
    /// `field IN (...)`, negated for `NOT IN`.
    In(Field, Vec<Val>, bool),
    /// `field IS EMPTY`, negated for `IS NOT EMPTY`.
    Empty(Field, bool),
    /// All of them.
    And(Vec<Cond>),
    /// Any of them.
    Or(Vec<Cond>),
    /// None of it.
    Not(Box<Cond>),
}

/// One key of `ORDER BY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    /// The field.
    pub field: Field,
    /// Largest first.
    pub descending: bool,
}

/// A whole query.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Query {
    /// What items must satisfy; `None` matches every item.
    pub cond: Option<Cond>,
    /// How to sort, at most three keys.
    pub order: Vec<Order>,
}

/// Why a query could not be read, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryError {
    /// The column the message is about, counted from 1.
    pub column: usize,
    /// The message, in words.
    pub message: String,
}
