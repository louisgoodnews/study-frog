//! Folders messages that create a note or a folder, and rename one.

use crate::effect::Effect;
use crate::folders_nav::selected_parent;
use crate::folders_types::{FolderEffect, FoldersMsg, NewFolderForm};
use crate::model::ui_language::label;
use crate::state::State;

/// Applies one create or rename message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: FoldersMsg) -> Vec<Effect> {
    match msg {
        FoldersMsg::StartNewNote => {
            let parent = selected_parent(&state.folders);
            vec![Effect::Folders(FolderEffect::CreateNote {
                folder: parent,
                title: label(&state.lang, "folders-default-note-title").into_owned(),
            })]
        }
        FoldersMsg::StartNewFolder => {
            let parent = selected_parent(&state.folders);
            state.folders.new_folder = Some(NewFolderForm {
                parent,
                name: label(&state.lang, "folders-dialog-new-title").into_owned(),
                is_stack: false,
            });
            Vec::new()
        }
        FoldersMsg::EditNewFolder(name, is_stack) => {
            if let Some(f) = &mut state.folders.new_folder {
                f.name = name;
                f.is_stack = is_stack;
            }
            Vec::new()
        }
        FoldersMsg::CommitNewFolder => {
            if let Some(f) = state.folders.new_folder.take() {
                let name = f.name.trim().to_owned();
                if !name.is_empty() {
                    return vec![Effect::Folders(FolderEffect::CreateFolder {
                        parent: f.parent,
                        name,
                        is_stack: f.is_stack,
                    })];
                }
            }
            Vec::new()
        }
        FoldersMsg::CancelNewFolder => {
            state.folders.new_folder = None;
            Vec::new()
        }
        FoldersMsg::StartRename(path) => {
            let name = path
                .rsplit_once('/')
                .map_or(path.as_str(), |(_, n)| n)
                .to_owned();
            state.folders.renaming = Some((path, name));
            Vec::new()
        }
        FoldersMsg::EditRename(text) => {
            if let Some((_, n)) = &mut state.folders.renaming {
                *n = text;
            }
            Vec::new()
        }
        FoldersMsg::CommitRename => {
            if let Some((src, new_name)) = state.folders.renaming.take() {
                let new_name = new_name.trim().to_owned();
                if !new_name.is_empty() {
                    return vec![Effect::Folders(FolderEffect::Rename { src, new_name })];
                }
            }
            Vec::new()
        }
        FoldersMsg::CancelRename => {
            state.folders.renaming = None;
            Vec::new()
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
