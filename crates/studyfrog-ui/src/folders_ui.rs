//! Pure update logic for the Folders view: the scan, the selection, the sort, the keys and the operations.
//! Creating and renaming are in `folders_ui/create.rs`, moving and deleting in `folders_ui/moves.rs`.
use crate::effect::EffectBrowse;
use crate::effect::EffectEditor;

pub use crate::folders_nav::{handle_key, open_entry, selected_parent};
pub use crate::folders_tree::{compare_entries, entries_from_vault, tree_visible_rows};

mod create;
mod moves;

use crate::effect::Effect;
use crate::folders_types::{FolderEffect, FoldersMsg};
use crate::state::{Notice, NoticeKind, State};

/// Update Folders state and produce effects. Opening an item moves the whole state, so it stays by value; every
/// other message goes to [`apply`], which works on the state in place.
pub fn update(state: State, msg: FoldersMsg) -> (State, Vec<Effect>) {
    match msg {
        FoldersMsg::Open(path) => open(state, path),
        msg => {
            let mut state = state;
            let fx = apply(&mut state, msg);
            (state, fx)
        }
    }
}

/// Applies one Folders message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: FoldersMsg) -> Vec<Effect> {
    match msg {
        FoldersMsg::Scan => vec![Effect::Folders(FolderEffect::Scan)],
        FoldersMsg::Scanned(Ok(entries)) => {
            state.folders.entries = entries;
            Vec::new()
        }
        FoldersMsg::Scanned(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: e,
            });
            Vec::new()
        }
        FoldersMsg::Select(path) => {
            state.folders.selected = Some(path);
            Vec::new()
        }
        FoldersMsg::ToggleExpand(path) => {
            if state.folders.expanded.contains(&path) {
                state.folders.expanded.remove(&path);
            } else {
                state.folders.expanded.insert(path);
            }
            Vec::new()
        }
        FoldersMsg::ExpandAll => {
            for entry in &state.folders.entries {
                if entry.is_folder {
                    state.folders.expanded.insert(entry.rel_path.clone());
                }
            }
            Vec::new()
        }
        FoldersMsg::CollapseAll => {
            state.folders.expanded.clear();
            Vec::new()
        }
        FoldersMsg::SetSort(order) => {
            state.folders.sort = order;
            Vec::new()
        }
        FoldersMsg::KeyAction(key) => handle_key(state, key),
        FoldersMsg::OpDone(Ok(info)) => {
            state.vault = Some(info);
            vec![
                Effect::Folders(FolderEffect::Scan),
                Effect::Browse(EffectBrowse::LoadLibrary),
            ]
        }
        FoldersMsg::OpDone(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: e,
            });
            Vec::new()
        }
        FoldersMsg::Browse(b) => {
            crate::folders_browse::apply_browse(&mut state.folders, b);
            Vec::new()
        }
        m @ (FoldersMsg::StartNewNote
        | FoldersMsg::StartNewFolder
        | FoldersMsg::EditNewFolder(..)
        | FoldersMsg::CommitNewFolder
        | FoldersMsg::CancelNewFolder
        | FoldersMsg::StartRename(_)
        | FoldersMsg::EditRename(_)
        | FoldersMsg::CommitRename
        | FoldersMsg::CancelRename) => create::apply(state, m),
        m => moves::apply(state, m),
    }
}

/// Opens a PDF in its viewer, or a note in the editor. Both change the whole state, so they take it by value.
fn open(state: State, path: String) -> (State, Vec<Effect>) {
    if path.ends_with(".pdf") {
        return crate::pdf_ui::open(state, path, 0);
    }
    if let Some(item) = state
        .library
        .items
        .iter()
        .find(|i| i.row.path.as_str() == path)
    {
        let uid = item.uid;
        let (state, mut fx) = crate::nav::navigate(state, crate::state::Screen::Editor);
        fx.push(Effect::Editor(EffectEditor::LoadDocument(uid)));
        return (state, fx);
    }
    (state, Vec::new())
}
