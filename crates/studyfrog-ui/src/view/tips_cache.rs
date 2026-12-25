//! Bounded static string interning and per-frame tooltip caching (STORY-0169).

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

/// Interns `text` into a bounded static cache (capped at 256 entries), or returns `None` when full.
pub(super) fn try_intern(text: String) -> Option<&'static str> {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return Some(existing);
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return Some(leaked);
    }
    None
}

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
pub(in crate::view) fn intern_static(text: String) -> &'static str {
    try_intern(text).unwrap_or("")
}

/// Returns a cached tooltip for `slot` under the active frame catalogue, allocating zero bytes on steady frames.
pub(in crate::view) fn cached(slot: usize, build: impl FnOnce() -> String) -> Cow<'static, str> {
    thread_local! {
        static CACHE: RefCell<(usize, Vec<Option<&'static str>>)> =
            const { RefCell::new((0, Vec::new())) };
    }
    let id = crate::view::image::catalogue_id();
    if id == 0 {
        return Cow::Owned(build());
    }
    CACHE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.0 != id {
            state.0 = id;
            state.1.clear();
        }
        if state.1.len() <= slot {
            state.1.resize(slot + 1, None);
        }
        if let Some(s) = state.1[slot] {
            return Cow::Borrowed(s);
        }
        let text = build();
        match try_intern(text.clone()) {
            Some(interned) => {
                state.1[slot] = Some(interned);
                Cow::Borrowed(interned)
            }
            None => Cow::Owned(text),
        }
    })
}
