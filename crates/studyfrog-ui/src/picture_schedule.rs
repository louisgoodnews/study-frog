//! The scheduling of inline pictures (DEC-0102): where a picture is in its load, from what the cache holds
//! and which decodes are queued on the worker. Pure, so it is tested without a display.

use std::collections::HashSet;

/// Where a picture is in its load, as the drawing sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Decoded and uploaded; its texture is in the cache.
    Ready,
    /// Refused, unreadable or not a picture; a miss held in the cache.
    Failed,
    /// Queued on the worker and not finished yet.
    Loading,
    /// Neither cached nor queued: a decode must be requested.
    Unrequested,
}

/// The state of the picture at an address. `cached` is what the cache holds for it: `Some(true)` for a
/// texture, `Some(false)` for a miss, `None` for nothing. `pending` holds the addresses queued on the worker.
pub fn state(cached: Option<bool>, pending: &HashSet<String>, uri: &str) -> State {
    match cached {
        Some(true) => State::Ready,
        Some(false) => State::Failed,
        None if pending.contains(uri) => State::Loading,
        None => State::Unrequested,
    }
}

/// Mark `uri` as queued. `true` when it was not queued before, so the caller submits the decode; a picture
/// that is already queued is never submitted twice.
pub fn queue(pending: &mut HashSet<String>, uri: &str) -> bool {
    pending.insert(uri.to_owned())
}

/// Mark `uri` as no longer queued, once its decode has come back.
pub fn finish(pending: &mut HashSet<String>, uri: &str) {
    pending.remove(uri);
}

#[cfg(test)]
mod tests;
