//! Puts a card for a new item on the first column of the board, linked to its stack.

use studyfrog_board::ops::BoardOp;
use studyfrog_core::uid::Uid;

use crate::create::IdSource;
use crate::create_more::{Created, NewKind};
use crate::kanban::{apply_board_op, board_or_default};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::links::{folder_of, kind_word, stack_uid};

/// Put a card for the new item on the first column of the board.
pub fn add_to_board(
    session: &mut VaultSession,
    info: &VaultInfo,
    (kind, created, parent): (NewKind, &Created, Option<&str>),
    ids: IdSource,
) -> Result<(), ServiceError> {
    let title = format!("{}: {}", kind_word(kind), created.title);
    let stack = folder_of(kind, created, parent).and_then(|f| stack_uid(info, &f));
    put_on_board(session, (title, stack), ids)
}

/// Put a card with this title (and stack link) on the first column of the board.
pub(super) fn put_on_board(
    session: &mut VaultSession,
    (title, stack): (String, Option<Uid>),
    ids: IdSource,
) -> Result<(), ServiceError> {
    let board = board_or_default(session, ids)?;
    let Some(first) = board.columns.first() else {
        return Ok(());
    };
    let board = apply_board_op(
        session,
        &BoardOp::AddCard {
            column: first.id,
            title: title.clone(),
        },
        ids,
    )?;
    let card = board.columns[0].cards.last().filter(|c| c.title == title);
    match (card, stack) {
        (Some(c), Some(stack)) => apply_board_op(
            session,
            &BoardOp::Update {
                card: c.id,
                title,
                notes: c.notes.clone(),
                stack: Some(stack),
                points: c.points,
            },
            ids,
        )
        .map(|_| ()),
        _ => Ok(()),
    }
}
