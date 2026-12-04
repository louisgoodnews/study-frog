//! Messages of the import: images pasted or picked into an item, and whole files imported into a vault.

use crate::effect::Effect;
use crate::msg::{Msg, MsgImport};
use crate::state::State;

/// Applies one import message, sending it to the image or the file import.
pub(super) fn import(state: State, msg: MsgImport) -> (State, Vec<Effect>) {
    match msg {
        MsgImport::PickImage(t) => crate::image_ui::pick(state, t),
        MsgImport::ImageAdded(t, r) => crate::image_ui::added(state, t, r),
        m @ (MsgImport::ImportPathEdited(_)
        | MsgImport::BrowseImportClicked
        | MsgImport::ImportFilePicked(_)
        | MsgImport::ImportClicked
        | MsgImport::Imported(_)) => crate::import_ui::update(state, Msg::Import(m)),
    }
}
