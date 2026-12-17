//! The board screen: state and update logic. Pure; every change is a [`BoardOp`] that the executor
//! applies through the service, so the rules (WIP limits, ordering) live in `studyfrog-board`.
use crate::effect::EffectPlanner;

use studyfrog_board::model::{Board, MoveMode, find_card};
use studyfrog_board::ops::BoardOp;
use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

pub use crate::kanban_msg::{BoardMsg, CardEdit};

/// What the board screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Kanban {
    /// The stored board, once loaded.
    pub board: Option<Board>,
    /// Moves may exceed WIP limits.
    pub force: bool,
    /// Title for a card about to be added.
    pub new_title: String,
    /// The card open for editing.
    pub edit: Option<CardEdit>,
}

/// Returns the move mode of the board: forced when the force option is set, strict otherwise.
fn mode(k: &Kanban) -> MoveMode {
    if k.force {
        MoveMode::Force
    } else {
        MoveMode::Strict
    }
}

/// Wraps a board operation in the effect that runs it in the planner.
fn command(op: BoardOp) -> Vec<Effect> {
    vec![Effect::Planner(EffectPlanner::BoardCommand(op))]
}

/// Shows `text` as an error notice and returns no effects.
fn fail(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Stores the loaded board, dropping the open card edit when its card is gone, or reports the load error.
fn loaded(state: &mut State, result: Result<Board, String>) -> Vec<Effect> {
    match result {
        Ok(board) => {
            state.kanban.edit = state
                .kanban
                .edit
                .take()
                .filter(|e| find_card(&board, e.card).is_some());
            state.kanban.board = Some(board);
            Vec::new()
        }
        Err(text) => fail(state, text),
    }
}

/// Adds a card to the first column of the board.
fn add(state: &mut State) -> Vec<Effect> {
    let first = state
        .kanban
        .board
        .as_ref()
        .and_then(|b| b.columns.first().map(|c| c.id));
    match first {
        Some(column) => add_in(state, column),
        None => Vec::new(),
    }
}

/// The card goes to the column with this name (the first one matching, ignoring case).
fn add_to(state: &mut State, name: &str) -> Vec<Effect> {
    let found = state.kanban.board.as_ref().and_then(|b| {
        b.columns
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name.trim()))
            .map(|c| c.id)
    });
    match found {
        Some(column) => add_in(state, column),
        None => fail(state, format!("No column named {}.", name.trim())),
    }
}

/// Add the card titled in the new-card field to `column`; an empty title adds nothing.
fn add_in(state: &mut State, column: Uid) -> Vec<Effect> {
    let title = state.kanban.new_title.trim().to_owned();
    if title.is_empty() {
        return Vec::new();
    }
    state.kanban.new_title = String::new();
    command(BoardOp::AddCard { column, title })
}

/// Opens the edit form of the card with the given id, copying its fields.
fn open(state: &mut State, id: Uid) -> Vec<Effect> {
    state.kanban.edit = state
        .kanban
        .board
        .as_ref()
        .and_then(|b| b.columns.iter().flat_map(|c| &c.cards).find(|c| c.id == id))
        .map(|c| CardEdit {
            card: c.id,
            title: c.title.clone(),
            notes: c.notes.clone(),
            stack: c.stack,
            points: c.points.map(|p| p.to_string()).unwrap_or_default(),
        });
    Vec::new()
}

/// Saves the open card edit as a board update, or reports that the estimate is not a whole number.
fn save_card(state: &mut State) -> Vec<Effect> {
    let Some(e) = state.kanban.edit.clone() else {
        return Vec::new();
    };
    let points = match e.points.trim() {
        "" => Ok(None),
        text => text.parse::<u32>().map(Some),
    };
    let Ok(points) = points else {
        return fail(state, "The estimate must be a whole number.".to_owned());
    };
    state.kanban.edit = None;
    command(BoardOp::Update {
        card: e.card,
        title: e.title,
        notes: e.notes,
        stack: e.stack,
        points,
    })
}

/// Applies a change to the open card edit, when there is one.
fn edit_field(state: &mut State, f: impl FnOnce(CardEdit) -> CardEdit) -> Vec<Effect> {
    state.kanban.edit = state.kanban.edit.take().map(f);
    Vec::new()
}

/// Applies one board message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: BoardMsg) -> Vec<Effect> {
    let m = mode(&state.kanban);
    match msg {
        BoardMsg::Loaded(result) => loaded(state, result),
        BoardMsg::Force(force) => {
            state.kanban.force = force;
            Vec::new()
        }
        BoardMsg::NewTitle(new_title) => {
            state.kanban.new_title = new_title;
            Vec::new()
        }
        BoardMsg::Add => add(state),
        BoardMsg::AddTo(name) => add_to(state, &name),
        BoardMsg::Move { card, to, index } => command(BoardOp::Move {
            card,
            to,
            index,
            mode: m,
        }),
        BoardMsg::Push(id) => command(BoardOp::Push(id, m)),
        BoardMsg::Pull(id) => command(BoardOp::Pull(id, m)),
        BoardMsg::Shift(id, by) => command(BoardOp::Shift(id, by)),
        BoardMsg::Remove(id) => command(BoardOp::Remove(id)),
        BoardMsg::Open(id) => open(state, id),
        BoardMsg::CloseCard => {
            state.kanban.edit = None;
            Vec::new()
        }
        BoardMsg::EditTitle(title) => edit_field(state, |e| CardEdit { title, ..e }),
        BoardMsg::EditNotes(notes) => edit_field(state, |e| CardEdit { notes, ..e }),
        BoardMsg::EditStack(stack) => edit_field(state, |e| CardEdit { stack, ..e }),
        BoardMsg::EditPoints(points) => edit_field(state, |e| CardEdit { points, ..e }),
        BoardMsg::SaveCard => save_card(state),
    }
}

/// Handle the board messages. The changes are applied in place by [`apply`].
pub fn update(state: &mut State, msg: BoardMsg) -> Vec<Effect> {
    apply(state, msg)
}
