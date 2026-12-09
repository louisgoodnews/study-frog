//! The editor's messages applied to the state in place: keep mine, revert, reload, close, and opening another item.

use super::build::previews;
use crate::effect::{Effect, EffectEditor};
use crate::msg::{Msg, MsgBrowse, MsgEditor};
use crate::state::{Screen, State};
use studyfrog_core::uid::Uid;

/// Applies the editor's in-place messages to the state and returns their effects.
pub(super) fn apply(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Editor(MsgEditor::KeepMineClicked) => keep_mine(state),
        Msg::Editor(MsgEditor::RevertClicked) => {
            revert(state);
            Vec::new()
        }
        Msg::Editor(MsgEditor::ReloadClicked) => reload(state),
        Msg::Editor(MsgEditor::OpenLink(target)) => {
            vec![Effect::Editor(EffectEditor::ResolveLink(target))]
        }
        Msg::Editor(MsgEditor::CloseEditor) => close(state),
        Msg::Browse(MsgBrowse::OpenItem(uid)) => open_item(state, uid),
        _ => Vec::new(),
    }
}

/// Opens another item: unsaved edits to the open one are saved first.
pub(super) fn open_item(state: &mut State, uid: Uid) -> Vec<Effect> {
    if state.editor.as_ref().is_some_and(|e| e.uid != uid) {
        let then = Msg::Browse(MsgBrowse::OpenItem(uid));
        if let Some(effects) = crate::editor_save::flush_before_in_place(state, then) {
            return effects;
        }
    }
    vec![Effect::Editor(EffectEditor::LoadDocument(uid))]
}

/// "Keep mine" after a conflict: read the file again for its new fingerprint and save the edits over it.
fn keep_mine(state: &mut State) -> Vec<Effect> {
    let Some(e) = state.editor.as_mut().filter(|e| e.conflict) else {
        return Vec::new();
    };
    e.keep_mine = true;
    vec![Effect::Editor(EffectEditor::LoadDocument(e.uid))]
}

/// Throws the unsaved edits of the form away, back to what is on disk.
fn revert(state: &mut State) {
    if let Some(e) = state.editor.as_mut() {
        e.form = e.original.clone();
        e.previews = previews(&e.form);
    }
}

/// Reads the open document again from disk.
fn reload(state: &State) -> Vec<Effect> {
    match &state.editor {
        Some(e) => vec![Effect::Editor(EffectEditor::LoadDocument(e.uid))],
        None => Vec::new(),
    }
}

/// Closes the editor after unsaved edits are saved, then shows the library.
fn close(state: &mut State) -> Vec<Effect> {
    if let Some(effects) =
        crate::editor_save::flush_before_in_place(state, Msg::Editor(MsgEditor::CloseEditor))
    {
        return effects;
    }
    state.editor = None;
    state.screen = Screen::Library;
    Vec::new()
}
