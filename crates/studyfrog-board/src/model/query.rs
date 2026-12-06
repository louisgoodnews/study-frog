//! Read-only queries over the board: where cards and columns are, and which columns are over.

use super::types::{Board, Column, Place};
use studyfrog_core::uid::Uid;

/// Locate a card.
pub fn find_card(b: &Board, id: Uid) -> Option<Place> {
    b.columns
        .iter()
        .enumerate()
        .find_map(|(c, col)| col.cards.iter().position(|k| k.id == id).map(|i| (c, i)))
}

/// Index of a column.
pub fn find_column(b: &Board, id: Uid) -> Option<usize> {
    b.columns.iter().position(|c| c.id == id)
}

/// Total number of cards.
pub fn card_count(b: &Board) -> usize {
    b.columns.iter().map(|c| c.cards.len()).sum()
}

/// True when the column holds more cards than its limit.
pub fn is_over_limit(c: &Column) -> bool {
    c.wip_limit.is_some_and(|l| c.cards.len() > l as usize)
}

/// Ids of the columns that are over their limit.
pub fn over_limit(b: &Board) -> Vec<Uid> {
    b.columns
        .iter()
        .filter(|c| is_over_limit(c))
        .map(|c| c.id)
        .collect()
}
