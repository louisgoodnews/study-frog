//! Constructors for new cards and the default board.

use super::types::{Board, Card, Column};
use studyfrog_core::uid::Uid;

/// A new card with no notes, stack or estimate.
pub fn card_new(id: Uid, title: &str) -> Card {
    Card {
        id,
        title: title.to_owned(),
        notes: String::new(),
        stack: None,
        points: None,
    }
}

/// The default board: Backlog, Doing (limit 3), Review, Done. `ids` names the four columns.
pub fn board_default(ids: [Uid; 4]) -> Board {
    let column = |id, name: &str, wip_limit| Column {
        id,
        name: name.to_owned(),
        wip_limit,
        cards: Vec::new(),
    };
    Board {
        columns: vec![
            column(ids[0], "Backlog", None),
            column(ids[1], "Doing", Some(3)),
            column(ids[2], "Review", None),
            column(ids[3], "Done", None),
        ],
    }
}
