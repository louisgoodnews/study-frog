//! The goals being edited on the Goals tab of a stack. Pure.

use crate::effect::Effect;
use crate::library_bulk::LibraryEffect;
use crate::model::ui_language::{label, label_args};
use crate::stack_tabs::{StackTab, tab_of};
use crate::stack_view_ui::open_folder;
use crate::state::{Notice, NoticeKind, State, VaultInfo};

/// Sets the notice to the given kind and text.
fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// The goals being edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goals {
    /// The stack's folder.
    pub folder: String,
    /// What the file holds.
    pub saved: String,
    /// What is typed.
    pub draft: String,
    /// A save is under way.
    pub saving: bool,
}

/// Marks the open stack's goals as saving and returns the effect that saves the draft, or nothing when no stack or goals are open.
pub(crate) fn save_goals(state: &mut State) -> Vec<Effect> {
    let uid = open_folder(state).and_then(|f| {
        let stacks = &state.vault.as_ref()?.overview.stacks;
        stacks.iter().find(|s| s.folder == f).map(|s| s.uid)
    });
    let (Some(uid), Some(g)) = (uid, state.library.stack_view.goals.as_mut()) else {
        return Vec::new();
    };
    g.saving = true;
    vec![Effect::Library(LibraryEffect::SaveGoals(
        uid,
        g.draft.clone(),
    ))]
}

/// Stores the saved goals and the vault info on success, or shows the error when saving failed.
pub(crate) fn goals_saved(
    state: &mut State,
    result: Result<Box<VaultInfo>, String>,
) -> Vec<Effect> {
    if let Some(g) = &mut state.library.stack_view.goals {
        g.saving = false;
    }
    match result {
        Ok(info) => {
            state.vault = Some(*info);
            if let Some(g) = &mut state.library.stack_view.goals {
                g.saved = g.draft.clone();
            }
            let text = label(&state.lang, "ui-items-goals-saved").into_owned();
            notice(state, NoticeKind::Info, text);
        }
        Err(e) => {
            let text = label_args(&state.lang, "ui-items-goals-save-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
        }
    }
    Vec::new()
}

/// Read the goals when the Goals tab of a stack is on screen and the ones held are for another stack.
pub fn sync_goals(state: &mut State) -> Vec<Effect> {
    let Some(folder) = open_folder(state).map(str::to_owned) else {
        return Vec::new();
    };
    let held = state
        .library
        .stack_view
        .goals
        .as_ref()
        .is_some_and(|g| g.folder == folder);
    if tab_of(&state.app, &folder) != StackTab::Goals || held {
        return Vec::new();
    }
    state.library.stack_view.goals = Some(Goals {
        folder: folder.clone(),
        saved: String::new(),
        draft: String::new(),
        saving: true,
    });
    let uid = state.vault.as_ref().and_then(|v| {
        v.overview
            .stacks
            .iter()
            .find(|s| s.folder == folder)
            .map(|s| s.uid)
    });
    let effect = uid.map(|u| Effect::Library(LibraryEffect::LoadGoals(folder, u)));
    effect.into_iter().collect()
}
