//! Messages of the browser. Opening an item is handled by the editor, the rest by the browser.

use crate::effect::Effect;
use crate::msg::{Msg, MsgBrowse};
use crate::state::State;

/// Applies one browser message, sending it to the browser or the editor as the message requires.
pub(super) fn browse(state: State, msg: MsgBrowse) -> (State, Vec<Effect>) {
    match msg {
        m @ (MsgBrowse::Select(_)
        | MsgBrowse::SearchEdited(_)
        | MsgBrowse::ItemsLoaded(_)
        | MsgBrowse::StatusCountsLoaded(_)
        | MsgBrowse::DraftEdited(..)
        | MsgBrowse::AddCardClicked
        | MsgBrowse::Created(_)) => crate::browse::update(state, Msg::Browse(m)),
        m @ (MsgBrowse::OpenItem(_)
        | MsgBrowse::BacklinksLoaded(..)
        | MsgBrowse::FamCurveLoaded(..)) => crate::editor::update(state, Msg::Browse(m)),
    }
}
