//! Checks on the input for a new item: its title or text, and the stack it goes into.

use studyfrog_store::stackmap::STACK_FILE;

use crate::create::{default_card_title, invalid};
use crate::create_choice::choice_question;
use crate::session::{ServiceError, VaultSession};

use super::types::{NewItem, NewKind};

/// A card whose front has cloze gaps needs no back: the gaps are the answer.
fn gapped(item: &NewItem<'_>) -> bool {
    item.kind == NewKind::Card && !studyfrog_md::cloze::cloze_groups(item.text).is_empty()
}

/// The title to use, or why the input is not enough.
pub(super) fn title_of(item: &NewItem<'_>) -> Result<String, ServiceError> {
    let given = item.title.trim();
    match item.kind {
        NewKind::Stack | NewKind::Note if given.is_empty() => Err(invalid("give it a title")),
        NewKind::Card | NewKind::Question
            if item.text.trim().is_empty()
                || (item.answer.trim().is_empty() && !gapped(item) && !choice_question(item)) =>
        {
            let (first, second) = if item.kind == NewKind::Card {
                ("front", "back")
            } else {
                ("prompt", "reference answer")
            };
            Err(invalid(&format!("it needs both a {first} and a {second}")))
        }
        _ if given.is_empty() => Ok(default_card_title(item.text)),
        _ => Ok(given.to_owned()),
    }
}

/// The folder of the stack an item goes into, which must be a stack.
pub(super) fn parent_dir(
    session: &VaultSession,
    folder: &str,
) -> Result<std::path::PathBuf, ServiceError> {
    let dir = session.root.join(folder);
    if folder.is_empty() || !dir.join(STACK_FILE).is_file() {
        return Err(invalid("that folder is not a stack"));
    }
    Ok(dir)
}
