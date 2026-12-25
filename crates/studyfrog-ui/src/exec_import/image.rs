//! Attaching a picture from the file picker to the open vault.
use crate::exec::Worker;
use crate::msg::{Msg, MsgImport};

/// Ask for a picture and copy it into the vault.
pub fn add_image(w: &mut Worker, target: crate::image_ui::ImageTarget) -> Msg {
    let picked = w
        .file_picker
        .and_then(|pick| pick(&crate::images::IMAGE_EXTENSIONS));
    let result = match (&w.session, picked) {
        (_, None) => Ok(None),
        (None, _) => Err(crate::view::help::tr("ui-exec-no-vault")),
        (Some(session), Some(path)) => studyfrog_service::images::add_image(session, &path)
            .map(Some)
            .map_err(|e| e.to_string()),
    };
    Msg::Import(MsgImport::ImageAdded(target, result))
}
