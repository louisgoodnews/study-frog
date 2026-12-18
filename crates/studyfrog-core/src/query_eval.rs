//! Running a query over the items of a vault: which items match and in what order. Pure and in memory: the
//! query is a tree of typed values, so nothing a user types is ever put into SQL.

use std::cmp::Ordering;

use crate::event::Difficulty;
use crate::plan::ItemKind;
use crate::priority::Priority;
use crate::query::{Cond, Op, Query};
use crate::status::Status;

mod compare;
mod order;

use compare::{cmp, is_empty};
use order::by_field;

/// One item as a query sees it. Text is compared without regard to case.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The file's path in the vault.
    pub path: String,
    /// The title.
    pub title: String,
    /// The text of the item (front and back, body).
    pub body: String,
    /// Note, card or question.
    pub kind: ItemKind,
    /// The effective status.
    pub status: Status,
    /// The folder and the title of the item's stack and of every stack above it.
    pub stacks: Vec<String>,
    /// The titles of the other stacks that reference the item.
    pub also_in: Vec<String>,
    /// The subjects of the stack, inherited.
    pub subjects: Vec<String>,
    /// The teachers of those subjects.
    pub teachers: Vec<String>,
    /// The tags.
    pub tags: Vec<String>,
    /// The effective priority.
    pub priority: Priority,
    /// The effective difficulty, if any.
    pub difficulty: Option<Difficulty>,
    /// Familiarity from 0 to 1; none for an item with no history.
    pub familiarity: Option<f32>,
    /// The day of the next review, counted from 1970-01-01.
    pub due_day: Option<i64>,
    /// How many reviews it has.
    pub reviews: u32,
    /// The day it was created.
    pub created_day: Option<i64>,
    /// The day it was last updated.
    pub updated_day: Option<i64>,
    /// The item's key (`FLASHCARD_500`), if it has one.
    pub key: Option<String>,
}

/// True when a row satisfies a condition on the given day.
fn holds(c: &Cond, row: &Row, today: i64) -> bool {
    match c {
        Cond::Cmp(f, op, v) => cmp(row, today, (*f, *op, v)),
        Cond::In(f, vals, negated) => {
            vals.iter().any(|v| cmp(row, today, (*f, Op::Eq, v))) != *negated
        }
        Cond::Empty(f, negated) => is_empty(row, *f) != *negated,
        Cond::And(parts) => parts.iter().all(|p| holds(p, row, today)),
        Cond::Or(parts) => parts.iter().any(|p| holds(p, row, today)),
        Cond::Not(inner) => !holds(inner, row, today),
    }
}

/// Whether the item satisfies the query's condition. `today` is a day counted from 1970-01-01.
pub fn matches(q: &Query, row: &Row, today: i64) -> bool {
    q.cond.as_ref().is_none_or(|c| holds(c, row, today))
}

/// The indices of the rows that match, in the order the query asks for (items equal on every key are by path).
pub fn run(q: &Query, rows: &[Row], today: i64) -> Vec<usize> {
    run_filtered(q, rows, today, &|_| true)
}

/// Like [`run`], looking only at the rows `keep` accepts (a stack, the inbox).
pub fn run_filtered(
    q: &Query,
    rows: &[Row],
    today: i64,
    keep: &dyn Fn(&Row) -> bool,
) -> Vec<usize> {
    let mut found: Vec<usize> = (0..rows.len())
        .filter(|i| keep(&rows[*i]) && matches(q, &rows[*i], today))
        .collect();
    found.sort_by(|a, b| {
        let keys = q.order.iter().map(|o| by_field(&rows[*a], &rows[*b], *o));
        keys.fold(Ordering::Equal, Ordering::then)
            .then_with(|| rows[*a].path.cmp(&rows[*b].path))
    });
    found
}
