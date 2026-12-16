//! In-rehearsal quick card/item editing.
//! Pauses the run, loads document front-matter, and updates item content on save.

mod comments;
mod load;
/// Saving an edited rehearsal card.
mod save;
mod types;

use comments::submit_comment;
use load::{doc_loaded, edit_saved, open_edit};
use save::save_edit;

use crate::effect::Effect;
use crate::modal::Modal;
use crate::state::State;

pub use crate::rehearsal_edit_doc::from_loaded;
pub use types::{EditCardModal, RehearsalEditEffect, RehearsalEditMsg};

/// Handle messages for in-rehearsal quick card editing. Opening pauses the run first; every other message is
/// applied by [`apply`].
pub fn update(state: &mut State, msg: RehearsalEditMsg) -> Vec<Effect> {
    match msg {
        RehearsalEditMsg::Open(uid) => open_edit(state, uid),
        other => apply(state, other),
    }
}

/// Applies a rehearsal edit message to the state and returns its effects. `Open` never reaches here:
/// [`update`] handles it, because it pauses the run first.
fn apply(state: &mut State, msg: RehearsalEditMsg) -> Vec<Effect> {
    match msg {
        RehearsalEditMsg::Open(_) => Vec::new(),
        RehearsalEditMsg::Loaded(uid, res) => {
            doc_loaded(state, uid, *res);
            Vec::new()
        }
        RehearsalEditMsg::EditTitle(t) => {
            with_modal(state, |m| m.title = t);
            Vec::new()
        }
        RehearsalEditMsg::EditText(t) => {
            with_modal(state, |m| m.text = t);
            Vec::new()
        }
        RehearsalEditMsg::EditAnswer(a) => {
            with_modal(state, |m| m.answer = a);
            Vec::new()
        }
        RehearsalEditMsg::EditTags(t) => {
            with_modal(state, |m| m.tags = t);
            Vec::new()
        }
        RehearsalEditMsg::Save => save_edit(state),
        RehearsalEditMsg::Saved(res) => edit_saved(state, res),
        RehearsalEditMsg::Close => {
            state.modal = None;
            Vec::new()
        }
        RehearsalEditMsg::ToggleComments => {
            if let Some(run) = &mut state.rehearse.run {
                run.show_comments = !run.show_comments;
            }
            Vec::new()
        }
        RehearsalEditMsg::DraftComment(t) => {
            if let Some(run) = &mut state.rehearse.run {
                run.comment_draft = t;
            }
            Vec::new()
        }
        RehearsalEditMsg::SubmitComment(uid) => submit_comment(state, uid),
    }
}

/// Edits the open item dialog in place. A modal that is not an item dialog is dropped, as before.
fn with_modal(state: &mut State, f: impl FnOnce(&mut EditCardModal)) {
    if let Some(Modal::EditItem(mut m)) = state.modal.take() {
        f(&mut m);
        state.modal = Some(Modal::EditItem(m));
    }
}
