//! The picture cache (DEC-0102): a map from a picture's address to what was loaded for it, least recently
//! used first, bounded by bytes. Dropping an entry drops what it holds, so a texture handle frees its GPU
//! memory when it leaves the cache. Pure.

use crate::picture_budget::CACHE_BUDGET_BYTES;

/// One cached picture: its address, what was loaded for it, and the bytes it takes.
#[derive(Clone)]
pub struct Entry<V> {
    key: String,
    value: V,
    bytes: usize,
}

/// The cached pictures, least recently used first, and the bytes they take in total.
#[derive(Clone, Default)]
pub struct PictureCache<V> {
    entries: Vec<Entry<V>>,
    bytes: usize,
}

/// The value held for `key`, which becomes the most recently used; `None` when it is not held.
pub fn lookup<V: Clone>(cache: &mut PictureCache<V>, key: &str) -> Option<V> {
    let at = cache.entries.iter().position(|e| e.key == key)?;
    let entry = cache.entries.remove(at);
    let value = entry.value.clone();
    cache.entries.push(entry);
    Some(value)
}

/// Hold `value` for `key` as the most recently used, then drop the least recently used pictures until the
/// cache is within [`CACHE_BUDGET_BYTES`]. The newest picture is never dropped, even when it alone is over
/// the budget, so a picture on screen is never removed by the one that follows it. The values dropped are
/// returned, so the caller can drop them outside any lock: a texture handle calls back into its context.
pub fn insert<V>(cache: &mut PictureCache<V>, key: &str, value: V, bytes: usize) -> Vec<V> {
    let mut dropped = Vec::new();
    if let Some(at) = cache.entries.iter().position(|e| e.key == key) {
        let old = cache.entries.remove(at);
        cache.bytes = cache.bytes.saturating_sub(old.bytes);
        dropped.push(old.value);
    }
    cache.entries.push(Entry {
        key: key.to_owned(),
        value,
        bytes,
    });
    cache.bytes += bytes;
    dropped.extend(trim(cache, CACHE_BUDGET_BYTES));
    dropped
}

/// Drop from the least recently used end until the cache holds at most `budget` bytes, keeping the newest
/// entry. Returns the values dropped, oldest first.
fn trim<V>(cache: &mut PictureCache<V>, budget: usize) -> Vec<V> {
    let mut dropped = Vec::new();
    while cache.bytes > budget && cache.entries.len() > 1 {
        let old = cache.entries.remove(0);
        cache.bytes = cache.bytes.saturating_sub(old.bytes);
        dropped.push(old.value);
    }
    dropped
}

#[cfg(test)]
mod tests;
