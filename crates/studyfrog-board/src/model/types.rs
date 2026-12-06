//! The board's data types: cards, columns, the board, move modes and refusals.

use studyfrog_core::uid::Uid;

/// A task card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// Identity.
    pub id: Uid,
    /// Title.
    pub title: String,
    /// Free-form notes.
    pub notes: String,
    /// A stack this task is about, if any.
    pub stack: Option<Uid>,
    /// Story points, if estimated.
    pub points: Option<u32>,
}

/// A column and the cards in it, top first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// Identity.
    pub id: Uid,
    /// Name.
    pub name: String,
    /// Work-in-progress limit; `None` means unlimited.
    pub wip_limit: Option<u32>,
    /// Cards in order.
    pub cards: Vec<Card>,
}

/// A kanban board: columns from left to right.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Board {
    /// Columns in order.
    pub columns: Vec<Column>,
}

/// How strictly WIP limits are applied when cards enter a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveMode {
    /// Refuse a move that would exceed the limit.
    Strict,
    /// Allow it; the column is then over its limit (visible, but the team chose it).
    Force,
}

/// Why an operation was refused. The board is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardError {
    /// No card has this id.
    NoSuchCard(Uid),
    /// No column has this id.
    NoSuchColumn(Uid),
    /// The target column is full.
    WipLimit {
        /// The full column.
        column: Uid,
        /// Its limit.
        limit: u32,
    },
    /// The card is already in the last column.
    AtLastColumn,
    /// The card is already in the first column.
    AtFirstColumn,
    /// An id is already in use.
    DuplicateId(Uid),
    /// The only column cannot be removed.
    LastRemainingColumn,
}

/// Where a card is: (column index, index in the column).
pub type Place = (usize, usize);
