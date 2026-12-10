//! What runs after every update: the notification list, the timing of the item page and the rows of the library.

use crate::effect::Effect;
use crate::state::{Notice, State};

mod errors;

/// Run `step` for `msg` and follow it with what the change makes necessary; the place the user was at before is
/// noted for the history. The state is changed in place: nothing moves it on each message, and the loop runs again
/// only when the step asks for a replay.
pub fn around(
    state: &mut State,
    msg: crate::msg::Msg,
    step: fn(&mut State, crate::msg::Msg) -> Vec<Effect>,
) -> Vec<Effect> {
    let mut msg = msg;
    let mut all = Vec::new();
    loop {
        let before = state.notice.clone();
        let before_errors = errors::shown(state);
        let there = crate::history::place_of(state);
        let reload = crate::library_ui::wants_reload(&msg);
        let visit = crate::editor_leave::visit(state);
        let effects = step(state, msg);
        crate::editor_leave::after(visit, state);
        all.extend(effects);
        all.extend(after(state, &before, reload));
        errors::track(&before_errors, state);
        crate::history::record(state, there);
        all.extend(crate::appearance_ui::remember_screen(state));
        match state.replay.take() {
            Some(again) => msg = *again,
            None => return all,
        }
    }
}

/// Follow a state change with what it makes necessary. `reload` says the message changed what the library shows.
pub fn after(state: &mut State, before: &Option<Notice>, reload: bool) -> Vec<Effect> {
    let mut effects = crate::notify::track(before, state);
    effects.extend(crate::view_time::sync(state));
    effects.extend(crate::library_ui::sync(state, reload));
    effects.extend(crate::stack_view_ui::sync(state));
    effects.extend(crate::stack_goals::sync_goals(state));
    effects.extend(crate::stack_view_ui::sync_data(state));
    crate::tutorial::sync(state);
    effects
}
