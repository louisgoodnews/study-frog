//! Comparison operators and the values a query compares with.

use crate::event::Difficulty;
use crate::plan::ItemKind;
use crate::priority::Priority;
use crate::status::Status;

/// How a comparison compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `=`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `~`
    Contains,
    /// `!~`
    NotContains,
}

/// A unit of a relative date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateUnit {
    /// Days.
    Day,
    /// Weeks.
    Week,
    /// Months.
    Month,
    /// Years.
    Year,
}

/// A date in a query: a fixed day, or a count of units from the day the query runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateVal {
    /// A day, counted from 1970-01-01.
    Day(i64),
    /// `7d`, `-14d`, `2w`, `1m`, `1y`; `today` is `0d`.
    Relative(i64, DateUnit),
}

/// A value, already checked against its field.
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    /// Free text (compared without regard to case).
    Text(String),
    /// A kind.
    Kind(ItemKind),
    /// A status.
    Status(Status),
    /// A priority.
    Priority(Priority),
    /// A difficulty.
    Difficulty(Difficulty),
    /// A number (familiarity).
    Num(f64),
    /// A whole number.
    Int(i64),
    /// A date.
    Date(DateVal),
}
