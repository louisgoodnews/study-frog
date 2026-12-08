//! The handle of a running sidecar process: its process ID and loopback port.

use serde::{Deserialize, Serialize};

/// Information about a running sidecar process handle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidecarProcessHandle {
    /// Process ID.
    pub pid: u32,
    /// Loopback port.
    pub port: u16,
}

/// Creates a new [`SidecarProcessHandle`].
pub fn new_sidecar_process_handle(pid: u32, port: u16) -> SidecarProcessHandle {
    SidecarProcessHandle { pid, port }
}
