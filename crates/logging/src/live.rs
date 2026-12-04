//! A per-layer filter whose rules can be replaced while the process runs.

use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use tracing::{Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Filter};

use crate::filter::ScopeFilter;

/// The rules that every layer of one subscriber reads, and that its handle writes.
pub type Shared = Arc<RwLock<ScopeFilter>>;

/// A filter that reads the rules in `shared` for each event, so a change takes effect at once.
#[derive(Clone, Debug)]
pub struct LiveFilter {
    /// The rules shared with the subscriber's handle.
    pub shared: Shared,
}

impl<S: Subscriber> Filter<S> for LiveFilter {
    fn enabled(&self, meta: &Metadata<'_>, cx: &Context<'_, S>) -> bool {
        read_rules(&self.shared).enabled(meta, cx)
    }
}

/// Reads the shared rules. A poisoned lock still yields its data, so logging never panics.
pub fn read_rules(shared: &Shared) -> RwLockReadGuard<'_, ScopeFilter> {
    shared.read().unwrap_or_else(PoisonError::into_inner)
}

/// Writes the shared rules. A poisoned lock still yields its data, so logging never panics.
pub fn write_rules(shared: &Shared) -> RwLockWriteGuard<'_, ScopeFilter> {
    shared.write().unwrap_or_else(PoisonError::into_inner)
}
