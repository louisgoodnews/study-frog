//! The configuration of a managed sidecar: its binary, model, loopback port and arguments.

use serde::{Deserialize, Serialize};

use super::ports::{PortRange, default_port_range};

/// Plain configuration data for starting a managed sidecar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidecarConfig {
    /// Binary executable path or name.
    pub binary_path: String,
    /// GGUF model path.
    pub model_path: String,
    /// Loopback host (must be 127.0.0.1 or localhost).
    pub host: String,
    /// Port (0 for ephemeral allocation).
    pub port: u16,
    /// Port range for scanning.
    pub port_range: PortRange,
    /// Context window size in tokens.
    pub context_size: u32,
    /// Inactivity timeout in seconds before auto-shutdown.
    pub idle_timeout_secs: u64,
    /// Ephemeral bearer token.
    pub api_key: Option<String>,
    /// CPU threads count.
    pub threads: Option<u32>,
    /// Whether to pass standard llama-server arguments.
    pub pass_server_args: bool,
    /// Additional arguments.
    pub extra_args: Vec<String>,
    /// Environment variables.
    pub env_vars: Vec<(String, String)>,
}

impl Default for SidecarConfig {
    fn default() -> Self {
        default_sidecar_config()
    }
}

/// Create a new configuration for sidecar execution with given binary and model paths.
pub fn new_sidecar_config(binary_path: &str, model_path: &str) -> SidecarConfig {
    SidecarConfig {
        binary_path: binary_path.to_string(),
        model_path: model_path.to_string(),
        host: "127.0.0.1".to_string(),
        port: 0,
        port_range: default_port_range(),
        context_size: 4096,
        idle_timeout_secs: 300,
        api_key: None,
        threads: None,
        pass_server_args: true,
        extra_args: Vec::new(),
        env_vars: Vec::new(),
    }
}

/// Create a default configuration for sidecar execution.
pub fn default_sidecar_config() -> SidecarConfig {
    new_sidecar_config("llama-server", "")
}

/// Produces a copy of [`SidecarConfig`] with an assigned port.
pub fn sidecar_config_with_port(mut config: SidecarConfig, port: u16) -> SidecarConfig {
    config.port = port;
    config
}

/// Produces a copy of [`SidecarConfig`] with an ephemeral API key.
pub fn sidecar_config_with_api_key(mut config: SidecarConfig, api_key: String) -> SidecarConfig {
    config.api_key = Some(api_key);
    config
}
