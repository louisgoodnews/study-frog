//! What runs after every update: the notification list, the timing of the item page and the rows of the library.

use crate::effect::Effect;
use crate::state::{Notice, State};

/// What one update does: the next state and the work it asks for.
pub type Stepped = (State, Vec<Effect>);

/// Run `step` for `msg` and follow it with what the change makes necessary; the place the user was at before is
/// noted for the history. The follow-up changes work on the state in place, so each step moves it once.
pub fn around(
    state: State,
    msg: crate::msg::Msg,
    step: fn(State, crate::msg::Msg) -> Stepped,
) -> Stepped {
    let (mut state, mut msg) = (state, msg);
    let mut all = Vec::new();
    loop {
        let before = state.notice.clone();
        let there = crate::history::place_of(&state);
        let reload = crate::library_ui::wants_reload(&msg);
        let visit = crate::editor_leave::visit(&state);
        let (mut next, effects) = step(state, msg);
        crate::editor_leave::after(visit, &mut next);
        all.extend(effects);
        all.extend(after(&mut next, &before, reload));
        crate::history::record(&mut next, there);
        all.extend(crate::appearance_ui::remember_screen(&mut next));
        match next.replay.take() {
            Some(again) => (state, msg) = (next, *again),
            None => return (next, all),
        }
    }
}

/// Follow a state change with what it makes necessary. `reload` says the message changed what the library shows.
pub fn after(state: &mut State, before: &Option<Notice>, reload: bool) -> Vec<Effect> {
    let mut effects = crate::notify::track(before, state);
    effects.extend(crate::view_time::sync(state));
    effects.extend(crate::library_ui::sync(state, reload));
    effects.extend(crate::stack_view_ui::sync(state));
    effects.extend(crate::stack_view_ui::sync_goals(state));
    effects.extend(crate::stack_view_ui::sync_data(state));
    crate::tutorial::sync(state);
    effects
}
