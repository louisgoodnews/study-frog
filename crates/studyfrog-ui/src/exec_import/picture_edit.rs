//! Making an edited or annotated copy of a vault picture: the service writes the new file, and the
//! source path plus result go back as a message.
use studyfrog_service::image_edit::EditOp;
use studyfrog_service::image_edit_vault::{
    annotate_picture as save_annotations, edit_picture as save_edit,
};
use studyfrog_service::image_marks::Mark;

use crate::exec::Worker;
use crate::msg::{Msg, MsgImport};

/// Writes the edited copy of the vault picture at `path` and reports `(path, result)`.
pub fn edit_picture(w: &mut Worker, path: &str, op: EditOp) -> Msg {
    let result = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(session) => save_edit(session, path, op).map_err(|e| e.to_string()),
    };
    Msg::Import(MsgImport::PictureEdited(path.to_owned(), result))
}

/// Writes the annotated copy of the vault picture at `path` and reports `(path, result)`.
pub fn annotate_picture(w: &mut Worker, path: &str, marks: &[Mark]) -> Msg {
    let result = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(session) => save_annotations(session, path, marks).map_err(|e| e.to_string()),
    };
    Msg::Import(MsgImport::PictureEdited(path.to_owned(), result))
}
