//! Tests of the sidecar status and its mapping to the backend status.

use studyfrog_agent::assistant_backend::BackendStatus;
use studyfrog_agent::sidecar_types::{
    SidecarStatus, is_sidecar_running, sidecar_status_to_backend_status,
};

#[test]
fn test_sidecar_status_conversions() {
    assert_eq!(
        sidecar_status_to_backend_status(&SidecarStatus::Stopped),
        BackendStatus::Stopped
    );
    assert_eq!(
        sidecar_status_to_backend_status(&SidecarStatus::Starting),
        BackendStatus::Starting
    );
    assert_eq!(
        sidecar_status_to_backend_status(&SidecarStatus::Running),
        BackendStatus::Ready
    );
    assert_eq!(
        sidecar_status_to_backend_status(&SidecarStatus::Stopping),
        BackendStatus::Stopped
    );
    assert_eq!(
        sidecar_status_to_backend_status(&SidecarStatus::Failed("oom".to_string())),
        BackendStatus::Error("oom".to_string())
    );
    assert!(!is_sidecar_running(&SidecarStatus::Stopped));
    assert!(is_sidecar_running(&SidecarStatus::Running));
}
