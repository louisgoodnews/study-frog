//! The editor: state and update logic. Pure.
use crate::msg::MsgBrowse;
use crate::msg::MsgEditor;

use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::Block;
use studyfrog_md::doc::Doc;

use crate::edit_form::EditForm;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::{NoticeKind, State};

/// A document open for editing.
pub type EditorState = Editor;

/// A document open for editing.
#[derive(Debug, Clone, PartialEq)]
pub struct Editor {
    /// The item.
    pub uid: Uid,
    /// Vault-relative path of the file.
    pub path: String,
    /// The document as last loaded or saved.
    pub doc: Doc,
    /// Fingerprint of the file as last loaded or saved.
    pub hash: u64,
    /// The form as last loaded or saved.
    pub original: EditForm,
    /// The form being edited.
    pub form: EditForm,
    /// Preview of each text area.
    pub previews: Vec<Vec<Block>>,
    /// The document and form being written, while a save is in flight.
    pub saving: Option<(Doc, EditForm)>,
    /// When the first edit not yet saved was made (Unix milliseconds).
    pub dirty_since: Option<i64>,
    /// Edits were made while a save ran: save again when it is done.
    pub again: bool,
    /// Why the last save failed.
    pub fail: Option<String>,
    /// The file changed outside StudyFrog; nothing is saved until the user chooses.
    pub conflict: bool,
    /// How many times the document was saved during this visit.
    pub saves: u32,
    /// "Keep mine" was chosen after a conflict: the next load keeps the edits.
    pub keep_mine: bool,
    /// What to do once everything is saved (leave, open another item, exit).
    pub after: Option<Box<Msg>>,
    /// Items whose text links to this one.
    pub backlinks: Vec<studyfrog_store::overview::ItemRow>,
    /// The familiarity over time, once read.
    pub curve: Option<Box<studyfrog_service::fam_curve::ItemCurve>>,
    /// The format-fit rows of the item, once read (STORY-0329): (format name, copy).
    pub fit_lines: Vec<(String, String)>,
    /// Whether the inline delete confirmation bar is shown.
    pub confirm_delete: bool,
}

/// True when the form differs from what is on disk.
pub fn is_dirty(e: &Editor) -> bool {
    e.form != e.original
}

/// Unsaved edits that navigation or opening another item must not lose.
pub fn has_unsaved_changes(state: &State) -> bool {
    state.editor.as_deref().is_some_and(is_dirty)
}

/// Building an editor from a loaded document, and the notices it shows.
mod build;
pub(crate) use build::notice;
use build::{editor_new, previews};

/// Applying the editor's in-place messages: keep mine, revert, reload, close and opening another item.
mod apply;
use apply::{apply, open_item};

mod link;
use link::link_resolved;

/// Loading a document into the editor.
mod loaded;
use loaded::loaded;

/// Handle the editor's messages in place. Every message changes the state and returns its effects.
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Editor(MsgEditor::DocumentLoaded(uid, result)) => loaded(state, uid, result),
        Msg::Browse(MsgBrowse::FamCurveLoaded(uid, Ok(curve))) => {
            crate::editor_edit::curve(state, uid, curve);
            Vec::new()
        }
        Msg::Browse(MsgBrowse::FormatFitLoaded(uid, result)) => {
            crate::editor_edit::format_fit(state, uid, result);
            Vec::new()
        }
        Msg::Browse(MsgBrowse::BacklinksLoaded(uid, result)) => {
            crate::editor_edit::backlinks(state, uid, result)
        }
        Msg::Editor(MsgEditor::Edit(action)) => crate::editor_edit::edit(state, action),
        Msg::Editor(MsgEditor::SaveClicked) => crate::editor_save::save(state),
        Msg::Editor(MsgEditor::Saved(result)) => crate::editor_save::saved(state, result),
        Msg::Editor(MsgEditor::LinkResolved(target, result)) => {
            link_resolved(state, &target, result)
        }
        Msg::Editor(
            MsgEditor::KeepMineClicked
            | MsgEditor::RevertClicked
            | MsgEditor::ReloadClicked
            | MsgEditor::OpenLink(_)
            | MsgEditor::CloseEditor,
        )
        | Msg::Browse(MsgBrowse::OpenItem(_)) => apply(state, msg),
        _ => Vec::new(),
    }
}
