//! The PDF viewer's picture cache: a bounded LRU by last use, with pages and thumbnails kept apart
//! (STORY-0085). Pure.
//!
//! `view.pictures` is ordered from least to most recently used. A new picture goes to the end; a
//! picture drawn on screen is moved to the end by `PdfMsg::Used` when it has fallen into the older
//! half of its kind (`stale`), so a steady screen sends no messages at all. Trimming drops from the
//! front, so the pictures that go are those not used for the longest time, and a picture on screen
//! is never dropped (it is always in the newer half, which is larger than what one frame adds).

use std::sync::Arc;

use studyfrog_pdf::render::Pixels;

use crate::effect::Effect;
use crate::pdf_types::{MAX_PAGE_PICTURES, MAX_THUMB_PICTURES, PageKey, PdfView, is_thumb};
use crate::state::State;

/// The pictures of the cache, least recently used first.
pub type Pictures = Vec<(PageKey, Arc<Pixels>)>;

/// The number of pictures kept in the cache: the thumbnail limit for thumbnails, otherwise the page limit.
fn cap(thumb: bool) -> usize {
    if thumb {
        MAX_THUMB_PICTURES
    } else {
        MAX_PAGE_PICTURES
    }
}

/// Drop the least recently used pictures of one kind (thumbnails or full pages) beyond `cap`.
fn trim_kind(pictures: &mut Pictures, thumb: bool, cap: usize) {
    let mut extra = pictures
        .iter()
        .filter(|(k, _)| is_thumb(*k) == thumb)
        .count()
        .saturating_sub(cap);
    pictures.retain(|(k, _)| {
        if is_thumb(*k) != thumb || extra == 0 {
            return true;
        }
        extra -= 1;
        false
    });
}

/// Keep pages and thumbnails within their own limits, so that one kind cannot push out the other.
pub fn trim(pictures: &mut Pictures) {
    trim_kind(pictures, false, cap(false));
    trim_kind(pictures, true, cap(true));
}

/// Whether the picture of `key` is held but has fallen into the older half of its kind, so that
/// drawing it should mark it as used again.
pub fn stale(view: &PdfView, key: PageKey) -> bool {
    let thumb = is_thumb(key);
    let newer = view
        .pictures
        .iter()
        .rev()
        .filter(|(k, _)| is_thumb(*k) == thumb)
        .position(|(k, _)| *k == key);
    newer.is_some_and(|n| n >= cap(thumb) / 2)
}

/// Move the picture of `key` to the most recently used end.
pub fn touch(pictures: &mut Pictures, key: PageKey) {
    if let Some(i) = pictures.iter().position(|(k, _)| *k == key) {
        let entry = pictures.remove(i);
        pictures.push(entry);
    }
}

/// `PdfMsg::Used`: the view drew these pictures.
pub(crate) fn used(state: &mut State, keys: Vec<PageKey>) -> Vec<Effect> {
    let Some(mut view) = state.pdf.clone() else {
        return Vec::new();
    };
    keys.into_iter().for_each(|k| touch(&mut view.pictures, k));
    crate::pdf_ui::set_view(state, *view);
    Vec::new()
}

#[cfg(test)]
mod tests;
