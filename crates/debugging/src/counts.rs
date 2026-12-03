//! Named event counters, kept for the life of the process.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// The process-wide counters, by name.
static COUNTS: OnceLock<Mutex<BTreeMap<String, u64>>> = OnceLock::new();

/// Locks the counters, recovering them if a panic poisoned the lock.
fn registry() -> MutexGuard<'static, BTreeMap<String, u64>> {
    COUNTS
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Adds one to the counter called `name`, saturating at `u64::MAX`.
pub fn count(name: &str) {
    let mut map = registry();
    let value = map.entry(name.to_string()).or_insert(0);
    *value = value.saturating_add(1);
}

/// Every counter and its value, sorted by name.
#[must_use]
pub fn counts() -> Vec<(String, u64)> {
    registry()
        .iter()
        .map(|(name, value)| (name.clone(), *value))
        .collect()
}

#[cfg(test)]
mod tests;
