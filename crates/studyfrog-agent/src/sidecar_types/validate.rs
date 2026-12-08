//! Checks that a sidecar configuration stays on loopback and within its invariants.

use std::net::IpAddr;

use super::config::SidecarConfig;
use super::errors::SidecarError;

/// Checks whether a hostname or IP string represents a loopback address.
pub fn is_loopback_host(host: &str) -> bool {
    if host == "localhost" || host == "127.0.0.1" || host == "::1" || host == "[::1]" {
        return true;
    }
    host.parse::<IpAddr>()
        .map(|ip| ip.is_loopback())
        .unwrap_or(false)
}

/// Validates that a [`SidecarConfig`] adheres to loopback security and invariant rules.
pub fn validate_sidecar_config(config: &SidecarConfig) -> Result<(), SidecarError> {
    if config.binary_path.trim().is_empty() {
        return Err(SidecarError::InvalidConfig("empty binary path".into()));
    }
    if !is_loopback_host(&config.host) {
        return Err(SidecarError::InvalidConfig("host is not loopback".into()));
    }
    if config.port_range.min_port == 0 || config.port_range.min_port > config.port_range.max_port {
        return Err(SidecarError::InvalidConfig("invalid port range".into()));
    }
    if config.context_size == 0 {
        return Err(SidecarError::InvalidConfig(
            "context size must be > 0".into(),
        ));
    }
    Ok(())
}
