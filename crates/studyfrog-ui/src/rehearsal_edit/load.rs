//! Opening the item editor on a loaded document, and closing it again after a save.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::Action;
use studyfrog_service::document::LoadedDoc;

use super::types::RehearsalEditEffect;
use crate::effect::{Effect, EffectRehearsal};
use crate::modal::Modal;
use crate::model::ui_language::{label, label_args};
use crate::rehearsal_edit_doc::from_loaded;
use crate::state::{Notice, NoticeKind, State};

/// Pause a running rehearsal, then ask for the item's document to edit.
pub(super) fn open_edit(state: &mut State, uid: Uid) -> Vec<Effect> {
    let running = state
        .rehearse
        .run
        .as_ref()
        .is_some_and(|r| r.session.run.state == studyfrog_core::run::RunState::Running);
    let mut effects = if running {
        crate::run_update::act(state, Action::Pause)
    } else {
        Vec::new()
    };
    effects.push(Effect::RehearsalEdit(RehearsalEditEffect::Load(uid)));
    effects
}

/// Open the item editor on the loaded document, or report that it could not be loaded.
pub(super) fn doc_loaded(state: &mut State, uid: Uid, res: Result<LoadedDoc, String>) {
    match res {
        Ok(loaded) => {
            state.modal = Some(Modal::EditItem(Box::new(from_loaded(loaded, uid))));
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "ui-modals-edit-load-failed", &[("error", &e)]),
            });
        }
    }
}

/// Close the editor and reload the item after a save, or show the save's error in the editor.
pub(super) fn edit_saved(state: &mut State, res: Result<Uid, String>) -> Vec<Effect> {
    match res {
        Ok(uid) => {
            state.modal = None;
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label(&state.lang, "ui-modals-edit-updated").into_owned(),
            });
            vec![Effect::Rehearsal(EffectRehearsal::LoadItem(uid))]
        }
        Err(e) => {
            if let Some(Modal::EditItem(m)) = state.modal.as_mut() {
                m.busy = false;
                m.error = Some(e);
            }
            Vec::new()
        }
    }
}
