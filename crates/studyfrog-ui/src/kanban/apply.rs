use super::*;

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
