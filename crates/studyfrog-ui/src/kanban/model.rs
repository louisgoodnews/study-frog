use super::*;
use crate::model::ui_language::{label, label_args};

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
pub(in super::super) fn mode(k: &Kanban) -> MoveMode {
    if k.force {
        MoveMode::Force
    } else {
        MoveMode::Strict
    }
}

/// Wraps a board operation in the effect that runs it in the planner.
pub(in super::super) fn command(op: BoardOp) -> Vec<Effect> {
    vec![Effect::Planner(EffectPlanner::BoardCommand(op))]
}

/// Shows `text` as an error notice and returns no effects.
pub(in super::super) fn fail(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Stores the loaded board, dropping the open card edit when its card is gone, or reports the load error.
pub(in super::super) fn loaded(state: &mut State, result: Result<Board, String>) -> Vec<Effect> {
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
pub(in super::super) fn add(state: &mut State) -> Vec<Effect> {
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
pub(in super::super) fn add_to(state: &mut State, name: &str) -> Vec<Effect> {
    let found = state.kanban.board.as_ref().and_then(|b| {
        b.columns
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name.trim()))
            .map(|c| c.id)
    });
    match found {
        Some(column) => add_in(state, column),
        None => {
            let text = label_args(
                &state.lang,
                "calendar-board-no-column",
                &[("name", name.trim())],
            );
            fail(state, text)
        }
    }
}

/// Add the card titled in the new-card field to `column`; an empty title adds nothing.
pub(in super::super) fn add_in(state: &mut State, column: Uid) -> Vec<Effect> {
    let title = state.kanban.new_title.trim().to_owned();
    if title.is_empty() {
        return Vec::new();
    }
    state.kanban.new_title = String::new();
    command(BoardOp::AddCard { column, title })
}

/// Opens the edit form of the card with the given id, copying its fields.
pub(in super::super) fn open(state: &mut State, id: Uid) -> Vec<Effect> {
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
pub(in super::super) fn save_card(state: &mut State) -> Vec<Effect> {
    let Some(e) = state.kanban.edit.clone() else {
        return Vec::new();
    };
    let points = match e.points.trim() {
        "" => Ok(None),
        text => text.parse::<u32>().map(Some),
    };
    let Ok(points) = points else {
        let text = label(&state.lang, "calendar-board-bad-estimate").into_owned();
        return fail(state, text);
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
pub(in super::super) fn edit_field(
    state: &mut State,
    f: impl FnOnce(CardEdit) -> CardEdit,
) -> Vec<Effect> {
    state.kanban.edit = state.kanban.edit.take().map(f);
    Vec::new()
}
