//! Sidecar process configuration and status types (ADR 0009, v0.9.0 roadmap 4.5).
//!
//! Follows Invariant P1 (zero inherent impls) and P6 (<= 250 lines).

mod config;
mod errors;
mod handle;
mod ports;
mod status;
mod validate;

pub use config::{
    SidecarConfig, default_sidecar_config, new_sidecar_config, sidecar_config_with_api_key,
    sidecar_config_with_port,
};
pub use errors::{PortError, SidecarError};
pub use handle::{SidecarProcessHandle, new_sidecar_process_handle};
pub use ports::{PortRange, default_port_range, new_port_range, port_range_contains};
pub use status::{SidecarStatus, is_sidecar_running, sidecar_status_to_backend_status};
pub use validate::{is_loopback_host, validate_sidecar_config};
