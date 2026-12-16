//! Links a new item to its stack, and names its kind for the board card.

use studyfrog_core::uid::Uid;

use crate::create_more::{Created, NewKind};
use crate::session::VaultInfo;

/// The word that starts a card title on the board: Stack, Note, Card or Question.
pub(super) fn kind_word(kind: NewKind) -> &'static str {
    match kind {
        NewKind::Stack => "Stack",
        NewKind::Note => "Note",
        NewKind::Card => "Card",
        NewKind::Question => "Question",
    }
}

/// The UID of the stack that lives in `folder`, if the vault has one.
pub(super) fn stack_uid(info: &VaultInfo, folder: &str) -> Option<Uid> {
    info.overview
        .stacks
        .iter()
        .find(|s| s.folder == folder)
        .map(|s| s.uid)
}

/// The folder a new item belongs to: a new stack is its own folder, any other item its parent.
pub(super) fn folder_of(kind: NewKind, created: &Created, parent: Option<&str>) -> Option<String> {
    match (kind, parent) {
        (NewKind::Stack, _) => created.path.strip_suffix("/_stack.md").map(str::to_owned),
        (_, parent) => parent.map(str::to_owned),
    }
}
