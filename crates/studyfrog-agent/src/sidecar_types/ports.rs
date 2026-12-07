//! The port range a sidecar may bind to, and the checks on it.

use serde::{Deserialize, Serialize};

use super::errors::PortError;

/// Port range specification for ephemeral binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRange {
    /// Minimum port in range (inclusive).
    pub min_port: u16,
    /// Maximum port in range (inclusive).
    pub max_port: u16,
}

/// Create a default port range for local sidecars (18000..=19000).
pub fn default_port_range() -> PortRange {
    PortRange {
        min_port: 18000,
        max_port: 19000,
    }
}

/// Constructs a valid [`PortRange`].
pub fn new_port_range(min_port: u16, max_port: u16) -> Result<PortRange, PortError> {
    if min_port == 0 || min_port > max_port {
        Err(PortError::InvalidRange(min_port, max_port))
    } else {
        Ok(PortRange { min_port, max_port })
    }
}

/// Checks whether a given port falls within a [`PortRange`].
pub fn port_range_contains(range: &PortRange, port: u16) -> bool {
    port >= range.min_port && port <= range.max_port
}
