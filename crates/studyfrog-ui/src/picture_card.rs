//! The picture budget of one card (DEC-0102): the pictures a card shows add up to at most the card budget,
//! and a picture past it shows its placeholder. A card starts with [`begin`], once per frame, from the
//! drawing of its blocks.

use eframe::egui::{self, Id};

use crate::picture_budget::CARD_BUDGET_BYTES;

/// The pictures a card shows in this frame: their addresses, each counted once, and their bytes.
#[derive(Clone, Default)]
pub struct CardPictures {
    uris: Vec<String>,
    bytes: usize,
}

/// The id under which the card's pictures are kept in the context memory.
fn card_key() -> Id {
    Id::NULL.with("studyfrog-card-pictures")
}

/// Start a new card: the pictures counted for the card before are forgotten.
pub fn begin(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(card_key(), CardPictures::default()));
}

/// Count the picture at `uri`, of `bytes` texture bytes, against the card being drawn. `false` when the
/// picture would take the card past its budget, so it must show its placeholder instead.
pub fn admit(ctx: &egui::Context, uri: &str, bytes: usize) -> bool {
    ctx.data_mut(|d| admit_in(d.get_temp_mut_or_default::<CardPictures>(card_key()), uri, bytes))
}

/// [`admit`] on the pictures of one card. A picture already counted is admitted again at no cost.
pub fn admit_in(card: &mut CardPictures, uri: &str, bytes: usize) -> bool {
    if card.uris.iter().any(|u| u == uri) {
        return true;
    }
    if card.bytes + bytes > CARD_BUDGET_BYTES {
        return false;
    }
    card.uris.push(uri.to_owned());
    card.bytes += bytes;
    true
}

#[cfg(test)]
mod tests;
