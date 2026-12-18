//! Building an editor from a loaded document, and the notice the editor shows. Pure.

use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::{Block, parse_blocks};
use studyfrog_service::document::LoadedDoc;

use super::Editor;
use crate::edit_form::{EditForm, form_from_doc};
use crate::state::{Notice, NoticeKind, State};

/// Shows `text` as a notice of `kind`. There is no effect to ask for.
pub(crate) fn notice(state: &mut State, kind: NoticeKind, text: impl Into<String>) {
    state.notice = Some(Notice {
        kind,
        text: text.into(),
    });
}

/// The preview blocks of each text area of the form.
pub(super) fn previews(form: &EditForm) -> Vec<Vec<Block>> {
    form.fields.iter().map(|f| parse_blocks(&f.text)).collect()
}

/// A new editor for a loaded document, with nothing saved or edited yet.
pub(super) fn editor_new(loaded: LoadedDoc, uid: Uid) -> Editor {
    let form = form_from_doc(&loaded.doc);
    Editor {
        uid,
        path: loaded.path,
        doc: loaded.doc,
        hash: loaded.hash,
        previews: previews(&form),
        original: form.clone(),
        form,
        saving: None,
        dirty_since: None,
        again: false,
        fail: None,
        conflict: false,
        saves: 0,
        after: None,
        keep_mine: false,
        backlinks: Vec::new(),
        curve: None,
        fit_lines: Vec::new(),
        confirm_delete: false,
    }
}
