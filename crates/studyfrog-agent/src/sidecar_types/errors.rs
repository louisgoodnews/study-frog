//! The error types of port selection and of sidecar process supervision.

use std::fmt;

/// Errors occurring during port selection and binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// Port range bounds are inverted or 0 (min, max).
    InvalidRange(u16, u16),
    /// No port available in range (min, max).
    NoPortAvailable(u16, u16),
    /// Bind call failed.
    BindFailed(String),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRange(min, max) => write!(f, "invalid port range: {min} > {max} or 0"),
            Self::NoPortAvailable(min, max) => write!(f, "no port available in {min}..={max}"),
            Self::BindFailed(msg) => write!(f, "port binding failed: {msg}"),
        }
    }
}

impl std::error::Error for PortError {}

/// Errors occurring during sidecar process supervision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidecarError {
    /// Process failed to spawn.
    ProcessSpawnFailed(String),
    /// No port could be found.
    PortUnavailable(String),
    /// Process with pid not found.
    ProcessNotFound(u32),
    /// Process terminated unexpectedly.
    ProcessTerminated(String),
    /// Process executable does not match target.
    ProcessMismatch(String),
    /// Config failed validation.
    InvalidConfig(String),
    /// I/O error occurred.
    Io(String),
    /// Timed out waiting for operation.
    Timeout(String),
}

impl fmt::Display for SidecarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProcessSpawnFailed(m) => write!(f, "process spawn failed: {m}"),
            Self::PortUnavailable(m) => write!(f, "port unavailable: {m}"),
            Self::ProcessNotFound(pid) => write!(f, "process not found for pid {pid}"),
            Self::ProcessTerminated(m) => write!(f, "process terminated: {m}"),
            Self::ProcessMismatch(m) => write!(f, "process mismatch: {m}"),
            Self::InvalidConfig(m) => write!(f, "invalid config: {m}"),
            Self::Io(m) => write!(f, "sidecar io error: {m}"),
            Self::Timeout(m) => write!(f, "sidecar timeout: {m}"),
        }
    }
}

impl std::error::Error for SidecarError {}
