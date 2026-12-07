//! The lifecycle status of a managed sidecar and its mapping to the backend status.

use serde::{Deserialize, Serialize};

use crate::assistant_backend::BackendStatus;

/// Current lifecycle status of the managed sidecar process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SidecarStatus {
    /// Not running and no child process held.
    #[default]
    Stopped,
    /// Spawning and waiting for health/port readiness.
    Starting,
    /// Actively running and ready to serve requests.
    Running,
    /// Graceful termination in progress.
    Stopping,
    /// Terminated or failed with error message.
    Failed(String),
}

/// Returns true if the sidecar status represents an active running process.
pub fn is_sidecar_running(status: &SidecarStatus) -> bool {
    matches!(status, SidecarStatus::Running)
}

/// Converts internal [`SidecarStatus`] into polymorphic [`BackendStatus`].
pub fn sidecar_status_to_backend_status(status: &SidecarStatus) -> BackendStatus {
    match status {
        SidecarStatus::Stopped | SidecarStatus::Stopping => BackendStatus::Stopped,
        SidecarStatus::Starting => BackendStatus::Starting,
        SidecarStatus::Running => BackendStatus::Ready,
        SidecarStatus::Failed(err) => BackendStatus::Error(err.clone()),
    }
}
