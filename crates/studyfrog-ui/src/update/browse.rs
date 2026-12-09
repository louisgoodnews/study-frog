//! Browser, editor and graph messages. Opening an item is handled by the editor, the rest by the browser.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::{Msg, MsgBrowse};
use crate::state::State;

/// Browser messages: the list, the search, the drafts and card creation. Opening an item goes to the editor.
pub(super) fn browse_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Browse(
            m @ (MsgBrowse::Select(_)
            | MsgBrowse::SearchEdited(_)
            | MsgBrowse::ItemsLoaded(_)
            | MsgBrowse::StatusCountsLoaded(_)
            | MsgBrowse::DraftEdited(..)
            | MsgBrowse::AddCardClicked
            | MsgBrowse::Created(_)),
        ) => in_place(state, |s| crate::browse::update(s, Msg::Browse(m))),
        Msg::Browse(
            m @ (MsgBrowse::OpenItem(_)
            | MsgBrowse::BacklinksLoaded(..)
            | MsgBrowse::FamCurveLoaded(..)),
        ) => in_place(state, |s| crate::editor::update(s, Msg::Browse(m))),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// Editor messages: the document, the edits, saving and the links in it.
pub(super) fn editor_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    in_place(state, |s| crate::editor::update(s, msg))
}

/// Graph messages: loading, frames, pan, zoom, hover and clicks.
pub(super) fn graph_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    in_place(state, |s| crate::graph::update(s, msg))
}
