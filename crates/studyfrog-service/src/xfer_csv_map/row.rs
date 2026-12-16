//! Turning one row into a card, a question or a note, or into the problems it has.

use studyfrog_core::plan::{ItemKind, item_kind_from_name};

use super::cells::{cell, clean_cell, name_of};
use super::words::{ANSWER_TYPE, find};
use crate::xfer_csv_types::{Mapping, Problem};
use crate::xfer_model::{XItem, item};

/// Builds the item of one row, or every problem of the row (kind, front, back) with its row number `n`
/// (counted from 1 over the file) and column name.
pub(super) fn row_item(
    row: &[String],
    m: &Mapping,
    n: usize,
    names: &[String],
) -> Result<XItem, Vec<Problem>> {
    let mut bad = Vec::new();
    let mut want = |at: usize, expected: &str, found: &str| {
        bad.push(Problem {
            row: n,
            column: name_of(names, at),
            expected: expected.to_owned(),
            found: found.to_owned(),
        });
    };
    let kind_text = cell(row, m.kind);
    let kind = if kind_text.is_empty() {
        Some(ItemKind::Card)
    } else {
        item_kind_from_name(kind_text)
    };
    if kind.is_none() {
        want(m.kind.unwrap_or(0), "card, question or note", kind_text);
    }
    let kind = kind.unwrap_or(ItemKind::Card);
    let (front, back) = (
        clean_cell(row, Some(m.front)),
        clean_cell(row, Some(m.back)),
    );
    let at = cell(row, find(names, &ANSWER_TYPE));
    let choice = kind == ItemKind::Question
        && (at.eq_ignore_ascii_case("single") || at.eq_ignore_ascii_case("multiple"));
    if front.is_empty() {
        want(m.front, "the text of the front", "");
    }
    if back.is_empty() && kind != ItemKind::Note && !choice {
        want(m.back, "the text of the back", "");
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut it = item(kind, cell(row, m.stack), &front, &back);
    it.title = cell(row, m.title).to_owned();
    if !at.is_empty() {
        it.extra.push(("answer_type".to_owned(), at.to_lowercase()));
    }
    let split_semi = |col| {
        cell(row, col)
            .split(';')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .collect()
    };
    it.tags = split_semi(m.tags);
    it.also_in = split_semi(m.also_in);
    Ok(it)
}
