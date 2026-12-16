//! Creating cards: the title a card gets, the card inputs, and writing one card file into a stack.

use std::path::PathBuf;

use studyfrog_md::doc::{CardDoc, Doc};
use studyfrog_md::render::render_doc;
use studyfrog_store::stackmap::STACK_FILE;

use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::check::{check_title, invalid, render_error};
use super::defaults::with_new_defaults;
use super::ids::{IdSource, meta};
use super::names::{slug, unique_name};
use super::write::{refresh, write_new};

/// The title of a card made without one: its first non-empty line.
pub fn default_card_title(front: &str) -> String {
    let clean = studyfrog_md::cloze::blank_cloze(&crate::content::unescape_newlines(front));
    clean
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("Card")
        .to_owned()
}

/// What a new card holds.
pub struct NewCard<'a> {
    /// Title; empty means "derive it from the front".
    pub title: &'a str,
    /// Prompt side.
    pub front: &'a str,
    /// Answer side.
    pub back: &'a str,
    /// Tags.
    pub tags: &'a [String],
}

/// Write one card file into the stack at `folder` without reindexing; the caller reindexes once
/// after writing any number of cards.
pub fn write_card(
    session: &VaultSession,
    folder: &str,
    card: &NewCard<'_>,
    ids: IdSource,
) -> Result<(), ServiceError> {
    if card.front.trim().is_empty() || card.back.trim().is_empty() {
        return Err(invalid("a card needs both a front and a back"));
    }
    let title = if card.title.trim().is_empty() {
        default_card_title(card.front)
    } else {
        card.title.trim().to_owned()
    };
    check_title(&title)?;
    let dir: PathBuf = session.root.join(folder);
    if !dir.join(STACK_FILE).is_file() {
        return Err(invalid("that folder is not a stack"));
    }
    let name = unique_name(&slug(&title), ".md", |n| dir.join(n).exists());
    let front = crate::content::unescape_newlines(card.front.trim_end());
    let back = crate::content::unescape_newlines(card.back.trim_end());
    let doc = with_new_defaults(Doc::Card(CardDoc {
        meta: meta(&title, card.tags, ids),
        reversible: false,
        front,
        back,
        extra: Vec::new(),
    }));
    let doc = crate::item_keys::with_new_key(&session.conn, doc)?;
    let text = render_doc(&doc).map_err(render_error)?;
    write_new(&dir.join(name), &text)
}

/// Create a card in the stack at `folder` (vault-relative). An empty title is derived from the front.
pub fn create_card(
    session: &mut VaultSession,
    folder: &str,
    title: &str,
    front: &str,
    back: &str,
    ids: IdSource,
) -> Result<VaultInfo, ServiceError> {
    let card = NewCard {
        title,
        front,
        back,
        tags: &[],
    };
    write_card(session, folder, &card, ids)?;
    refresh(session)
}
