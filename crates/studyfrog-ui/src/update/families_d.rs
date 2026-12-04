//! Console, home, modal, chrome, achievements and logs messages.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Console, home, modal, chrome, achievements and logs messages.
pub(super) fn shell_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Console(m) => crate::console_ui::update(state, m),
        Msg::Home(m) => crate::home_ui::update(state, m),
        Msg::Modal(m) => crate::modal::update(state, m),
        Msg::Chrome(m) => crate::chrome::update(state, m),
        Msg::Achievements(m) => crate::achievements::update(state, m),
        Msg::Logs(m) => crate::logs_ui::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
