//! Ordering query results by one sort key, with missing values last.

use std::cmp::Ordering;

use super::Row;
use super::compare::{difficulty_rank, priority_rank};
use crate::query::{Field, Order};

/// Order two optional values with a missing one last, whichever way the order runs.
fn missing_last<T: PartialOrd>(a: Option<T>, b: Option<T>, descending: bool) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => {
            let o = x.partial_cmp(&y).unwrap_or(Ordering::Equal);
            if descending { o.reverse() } else { o }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Order two rows by one sort key.
pub(super) fn by_field(a: &Row, b: &Row, o: Order) -> Ordering {
    let d = o.descending;
    let text = |x: &str, y: &str| missing_last(Some(x.to_lowercase()), Some(y.to_lowercase()), d);
    match o.field {
        Field::Title => text(&a.title, &b.title),
        Field::Path | Field::Stack => text(&a.path, &b.path),
        Field::Type => missing_last(Some(a.kind as u8), Some(b.kind as u8), d),
        Field::Status => missing_last(Some(a.status as u8), Some(b.status as u8), d),
        Field::Priority => missing_last(
            Some(priority_rank(a.priority)),
            Some(priority_rank(b.priority)),
            d,
        ),
        Field::Difficulty => missing_last(
            a.difficulty.map(difficulty_rank),
            b.difficulty.map(difficulty_rank),
            d,
        ),
        Field::Familiarity => missing_last(a.familiarity, b.familiarity, d),
        Field::Due => missing_last(a.due_day, b.due_day, d),
        Field::Reviews => missing_last(Some(a.reviews), Some(b.reviews), d),
        Field::Created => missing_last(a.created_day, b.created_day, d),
        Field::Updated => missing_last(a.updated_day, b.updated_day, d),
        Field::Key => crate::item_key::key_order(a.key.as_deref(), b.key.as_deref(), d),
        Field::Text | Field::Subject | Field::Teacher | Field::Tag => Ordering::Equal,
    }
}
