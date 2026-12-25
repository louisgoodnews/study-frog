//! Reading and changing the kanban board of the open vault.
use studyfrog_board::ops::BoardOp;
use studyfrog_service::kanban::{apply_board_op, board_or_default};
use studyfrog_service::session::{ServiceError, VaultSession};

use super::ids;
use crate::exec::Worker;
use crate::kanban::BoardMsg;
use crate::msg::Msg;

/// Run a board read or write on the open vault and report the board.
fn board_msg(
    w: &mut Worker,
    f: impl FnOnce(&mut VaultSession) -> Result<studyfrog_board::model::Board, ServiceError>,
) -> Msg {
    let result = match &mut w.session {
        Some(s) => f(s).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Board(BoardMsg::Loaded(result))
}

/// Read the board, creating the default one on first use.
pub fn load_board(w: &mut Worker, now_ns: i64) -> Msg {
    board_msg(w, |s| board_or_default(s, ids(now_ns)?))
}

/// Apply a board command.
pub fn board_command(w: &mut Worker, op: &BoardOp, now_ns: i64) -> Msg {
    board_msg(w, |s| apply_board_op(s, op, ids(now_ns)?))
}
