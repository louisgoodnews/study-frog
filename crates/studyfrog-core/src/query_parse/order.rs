//! The `ORDER BY` clause of the query parser: the sort keys after the condition.

use crate::query::{MAX_ORDER_KEYS, Order};
use crate::query_cond::field_of;
use crate::query_cursor::{Cursor, Parsed, fail, is_sym, is_word, missing_at, peek, take};
use crate::query_fields::{can_sort, field_name};

/// Read an `ORDER BY` clause from its `ORDER` word: `BY field [ASC|DESC], ...`, at most three keys.
pub(super) fn order_by(c: &mut Cursor) -> Parsed<Vec<Order>> {
    let order = take(c).cloned();
    let Some(order) = order else {
        return Ok(Vec::new());
    };
    if !is_word(peek(c), "BY") {
        let col = peek(c).map_or(order.end, |t| t.col);
        return fail(col, format!("Expected BY after ORDER at column {col}"));
    }
    let by = take(c).cloned().unwrap_or(order);
    let mut keys: Vec<Order> = Vec::new();
    loop {
        let (field, ft) = field_of(c, Some(&by))?;
        if !can_sort(field) {
            return fail(
                ft.col,
                format!(
                    "A result cannot be sorted by `{}` (column {})",
                    field_name(field),
                    ft.col
                ),
            );
        }
        let descending = is_word(peek(c), "DESC");
        c.pos += usize::from(descending || is_word(peek(c), "ASC"));
        keys.push(Order { field, descending });
        if keys.len() > MAX_ORDER_KEYS {
            return fail(
                ft.col,
                format!(
                    "ORDER BY takes at most {MAX_ORDER_KEYS} keys (column {})",
                    ft.col
                ),
            );
        }
        if !is_sym(peek(c), ",") {
            return Ok(keys);
        }
        c.pos += 1;
        by_after_comma(c)?;
    }
}

/// Fail unless another field follows a comma in an `ORDER BY` clause.
fn by_after_comma(c: &Cursor) -> Parsed<()> {
    match peek(c) {
        Some(_) => Ok(()),
        None => fail(
            missing_at(c),
            format!("Expected a field after `,` at column {}", missing_at(c)),
        ),
    }
}
