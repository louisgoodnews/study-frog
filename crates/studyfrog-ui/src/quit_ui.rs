//! Leaving StudyFrog from its own red button. Unsaved edits in the editor are saved first, then the window closes. Pure.

use crate::effect::Effect;
use crate::state::State;

/// What the user did about leaving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitMsg {
    /// The Exit button was pressed.
    Ask,
}

/// Applies the Exit button to the state: closes at once, or after the editor's edits are on disk.
pub(crate) fn apply(state: &mut State, msg: QuitMsg) -> Vec<Effect> {
    let QuitMsg::Ask = msg;
    let then = crate::msg::Msg::Chrome(crate::chrome::ChromeMsg::Quit(QuitMsg::Ask));
    if let Some(effects) = crate::editor_save::flush_before_in_place(state, then) {
        return effects;
    }
    state.chrome.quit = true;
    Vec::new()
}
