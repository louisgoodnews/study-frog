//! Virtual inline card indexing and lifecycle sync (TASK-0270, STORY-0161).
//!
//! Indexes inline flashcards parsed from note markdown into SQLite as virtual items,
//! deriving deterministic Uids to ensure stable identity across edits.
//! Pure functions, zero inherent impls (P1).

use studyfrog_core::uid::Uid;
use studyfrog_md::inline_cards::scan_inline_cards;

use crate::hash::{combine, hash_bytes};

pub use crate::inline_index_sync::{
    ensure_inline_cards_table, load_inline_cards, sync_inline_cards,
};

/// A virtual inline card extracted from a markdown note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualInlineCard {
    /// Owning note item UID.
    pub parent_uid: Uid,
    /// Deterministically derived virtual item UID.
    pub virtual_uid: Uid,
    /// Front or prompt of the card.
    pub term: String,
    /// Back or answer of the card.
    pub definition: String,
    /// 1-based line number in source markdown note.
    pub line_number: usize,
}

/// Derives a deterministic 128-bit UID for a virtual card from parent UID, line number, and term.
///
/// Ensures edits to the definition on the same line keep a stable identity.
pub fn derive_virtual_uid(parent_uid: &Uid, line_number: usize, term: &str) -> Uid {
    let mut payload = Vec::with_capacity(16 + 8 + term.len());
    payload.extend_from_slice(&parent_uid.0.to_le_bytes());
    payload.extend_from_slice(&(line_number as u64).to_le_bytes());
    payload.extend_from_slice(term.as_bytes());

    let h1 = hash_bytes(&payload);
    let h2 = combine(
        0x9e37_79b9_7f4a_7c15,
        hash_bytes(&[b"virtual_inline_card:", payload.as_slice()].concat()),
    );
    let raw = ((h1 as u128) << 64) | (h2 as u128);
    Uid(if raw == 0 { 1 } else { raw })
}

/// Extracts virtual inline cards from note markdown for a given parent item UID.
pub fn extract_virtual_cards(parent_uid: Uid, markdown: &str) -> Vec<VirtualInlineCard> {
    let scanned = scan_inline_cards(markdown);
    let mut cards = Vec::with_capacity(scanned.len());
    for item in scanned {
        let virtual_uid = derive_virtual_uid(&parent_uid, item.line_number, &item.term);
        cards.push(VirtualInlineCard {
            parent_uid,
            virtual_uid,
            term: item.term,
            definition: item.definition,
            line_number: item.line_number,
        });
    }
    cards
}
