//! A registry of named snapshot providers. Each provider returns plain data about one component.
//!
//! The registry is a value that the application owns and passes around. There is no global state.

use std::collections::BTreeMap;

use serde::Serialize;

/// One named snapshot: key-value data about one component, sorted by key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    /// The component's name.
    pub name: String,
    /// The component's state, as text.
    pub fields: BTreeMap<String, String>,
}

/// A named function that reads one component's state as plain data.
#[derive(Clone, Copy, Debug)]
pub struct Provider {
    /// The component's name.
    pub name: &'static str,
    /// Reads the component's current state.
    pub read: fn() -> BTreeMap<String, String>,
}

/// The providers, in the order they were registered.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    /// Every registered provider.
    pub providers: Vec<Provider>,
}

/// Returns `registry` with `provider` added at the end.
#[must_use]
pub fn register(mut registry: Registry, provider: Provider) -> Registry {
    registry.providers.push(provider);
    registry
}

/// Reads every provider, in registration order.
#[must_use]
pub fn snapshot_all(registry: &Registry) -> Vec<Snapshot> {
    registry
        .providers
        .iter()
        .map(|provider| Snapshot {
            name: provider.name.to_string(),
            fields: (provider.read)(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
