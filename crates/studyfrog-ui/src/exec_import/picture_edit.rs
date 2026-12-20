//! Making an edited copy of a vault picture (a turn or a crop): the service writes the new file, and the
//! result goes back as a message.
use studyfrog_service::image_edit::EditOp;
use studyfrog_service::image_edit_vault::edit_picture as save_edit;

use crate::exec::Worker;
use crate::msg::{Msg, MsgImport};

/// Writes the edited copy of the vault picture at `path` and reports its new path, or the error text.
pub fn edit_picture(w: &mut Worker, path: &str, op: EditOp) -> Msg {
    let result = match &w.session {
        None => Err("no vault is open".to_owned()),
        Some(session) => save_edit(session, path, op).map_err(|e| e.to_string()),
    };
    Msg::Import(MsgImport::PictureEdited(result))
}
