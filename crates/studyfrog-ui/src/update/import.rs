//! Import messages: images pasted or picked into an item, and whole files imported into a vault.

use crate::effect::Effect;
use crate::msg::{Msg, MsgImport};
use crate::state::State;

/// Routes an import message to the image import or the file import.
pub(super) fn import_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Import(MsgImport::PickImage(t)) => crate::image_ui::pick(state, t),
        Msg::Import(MsgImport::ImageAdded(t, r)) => crate::image_ui::added(state, t, r),
        Msg::Import(
            m @ (MsgImport::ImportPathEdited(_)
            | MsgImport::BrowseImportClicked
            | MsgImport::ImportFilePicked(_)
            | MsgImport::ImportClicked
            | MsgImport::Imported(_)),
        ) => crate::import_ui::update(state, Msg::Import(m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
