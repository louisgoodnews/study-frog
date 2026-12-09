//! Console, home, modal, chrome, achievements and logs messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Console, home, modal, chrome, achievements and logs messages.
pub(super) fn shell_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Console(m) => in_place(state, |s| crate::console_ui::update(s, m)),
        Msg::Home(m) => in_place(state, |s| crate::home_ui::update(s, m)),
        Msg::Modal(m) => in_place(state, |s| crate::modal::update(s, m)),
        Msg::Chrome(m) => in_place(state, |s| crate::chrome::update(s, m)),
        Msg::Achievements(m) => in_place(state, |s| crate::achievements::update(s, m)),
        Msg::Logs(m) => in_place(state, |s| crate::logs_ui::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
