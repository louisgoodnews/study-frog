//! Comparing one row field with a query value: text, lists, numbers, dates and missing values.

use super::Row;
use crate::civil::{add_months, date_from_days, date_to_days};
use crate::event::Difficulty;
use crate::priority::{PRIORITIES, Priority};
use crate::query::{DateUnit, DateVal, Field, Op, Val};

/// The day a date means, counted from 1970-01-01; a relative date counts from `today`.
fn day_of(d: DateVal, today: i64) -> i64 {
    let shifted =
        |months: i64| add_months(date_from_days(today), months).map_or(today, date_to_days);
    match d {
        DateVal::Day(day) => day,
        DateVal::Relative(n, DateUnit::Day) => today + n,
        DateVal::Relative(n, DateUnit::Week) => today + 7 * n,
        DateVal::Relative(n, DateUnit::Month) => shifted(n),
        DateVal::Relative(n, DateUnit::Year) => shifted(12 * n),
    }
}

/// A familiarity as a number to compare with what the user typed: four decimals, so that 0.9 stored as `f32` is 0.9.
fn rounded(f: f32) -> f64 {
    (f64::from(f) * 10_000.0).round() / 10_000.0
}

/// A priority place in `PRIORITIES`, for comparing.
pub(super) fn priority_rank(p: Priority) -> i64 {
    PRIORITIES.iter().position(|x| *x == p).unwrap_or(0) as i64
}

/// A difficulty as a rank: easy lowest, difficult highest.
pub(super) fn difficulty_rank(d: Difficulty) -> i64 {
    match d {
        Difficulty::Easy => 0,
        Difficulty::Medium => 1,
        Difficulty::Difficult => 2,
    }
}

/// Compare two values with an operator; `~` and `!~` never apply to ordered values.
fn compare<T: PartialOrd>(op: Op, have: T, want: T) -> bool {
    match op {
        Op::Eq => have == want,
        Op::Ne => have != want,
        Op::Lt => have < want,
        Op::Le => have <= want,
        Op::Gt => have > want,
        Op::Ge => have >= want,
        Op::Contains | Op::NotContains => false,
    }
}

/// A comparison against a value that may be missing: a missing value matches only `!=`.
fn compare_opt<T: PartialOrd>(op: Op, have: Option<T>, want: T) -> bool {
    match have {
        Some(h) => compare(op, h, want),
        None => op == Op::Ne,
    }
}

/// Compare two texts without regard to case, using the meaning of the operator for text.
fn text_compare(op: Op, have: &str, want: &str) -> bool {
    let (h, w) = (have.to_lowercase(), want.to_lowercase());
    match op {
        Op::Eq => h == w,
        Op::Ne => h != w,
        Op::Contains => h.contains(&w),
        Op::NotContains => !h.contains(&w),
        _ => false,
    }
}

/// True when some entry of `have` equals `want` without regard to case.
fn any_equal(have: &[String], want: &str) -> bool {
    have.iter()
        .any(|h| h.eq_ignore_ascii_case(want) || h.to_lowercase() == want.to_lowercase())
}

/// Compare a list field with a text: `=` means some entry matches, `!=` means none does.
fn list_compare(op: Op, have: &[String], want: &str) -> bool {
    let found = any_equal(have, want);
    if op == Op::Ne { !found } else { found }
}

/// Whether one row field satisfies `field op value`.
pub(super) fn cmp(row: &Row, today: i64, (field, op, val): (Field, Op, &Val)) -> bool {
    match (field, val) {
        (Field::Text, Val::Text(w)) => text_compare(op, &format!("{} {}", row.title, row.body), w),
        (Field::Title, Val::Text(w)) => text_compare(op, &row.title, w),
        (Field::Path, Val::Text(w)) => text_compare(op, &row.path, w),
        (Field::Key, Val::Text(w)) => crate::item_key::key_matches(op, row.key.as_deref(), w),
        (Field::Type, Val::Kind(k)) => compare(op, row.kind == *k, true),
        (Field::Status, Val::Status(s)) => compare(op, row.status == *s, true),
        (Field::Stack, Val::Text(w)) => list_compare(op, &row.stacks, w),
        (Field::Subject, Val::Text(w)) => list_compare(op, &row.subjects, w),
        (Field::Teacher, Val::Text(w)) => list_compare(op, &row.teachers, w),
        (Field::Tag, Val::Text(w)) => list_compare(op, &row.tags, w),
        (Field::Priority, Val::Priority(p)) => {
            compare(op, priority_rank(row.priority), priority_rank(*p))
        }
        (Field::Difficulty, Val::Difficulty(d)) => {
            compare_opt(op, row.difficulty.map(difficulty_rank), difficulty_rank(*d))
        }
        (Field::Familiarity, Val::Num(n)) => compare_opt(op, row.familiarity.map(rounded), *n),
        (Field::Reviews, Val::Int(n)) => compare(op, i64::from(row.reviews), *n),
        (Field::Due, Val::Date(d)) => compare_opt(op, row.due_day, day_of(*d, today)),
        (Field::Created, Val::Date(d)) => compare_opt(op, row.created_day, day_of(*d, today)),
        (Field::Updated, Val::Date(d)) => compare_opt(op, row.updated_day, day_of(*d, today)),
        _ => false,
    }
}
/// Whether a row field has no value; the fields that always have one are never empty.
pub(super) fn is_empty(row: &Row, field: Field) -> bool {
    match field {
        Field::Subject => row.subjects.is_empty(),
        Field::Teacher => row.teachers.is_empty(),
        Field::Tag => row.tags.is_empty(),
        Field::Difficulty => row.difficulty.is_none(),
        Field::Familiarity => row.familiarity.is_none(),
        Field::Due => row.due_day.is_none(),
        Field::Created => row.created_day.is_none(),
        Field::Updated => row.updated_day.is_none(),
        Field::Key => row.key.is_none(),
        _ => false,
    }
}
