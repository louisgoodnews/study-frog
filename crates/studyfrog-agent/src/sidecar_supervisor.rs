//! Five-minute idle auto-shutdown and memory reclamation supervisor (TASK-0272).
//!
//! Supervises the lifecycle of a managed local SLM sidecar process. Automatically
//! shuts down the child process after 5 minutes (default 300 seconds) of inactivity
//! to reclaim 100% of memory and avoid zombie processes.
//!
//! Adheres strictly to Design Principles:
//! - P1: Zero inherent impl blocks; all operational logic in free functions.
//! - P6: Maximum 250 lines per source file.

mod child;
mod idle;

pub use child::{SidecarChild, is_child_alive, stop_child};
pub use idle::{is_idle_expired, record_activity, remaining_idle_secs};

use crate::sidecar_types::{SidecarProcessHandle, SidecarStatus};

/// Default inactivity timeout before auto-shutdown: 300 seconds (5 minutes).
pub const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 300;

/// Supervisor state machine for a managed local sidecar process.
///
/// Holds current process status, last activity timestamp, idle timeout threshold,
/// and optional child process handle.
#[derive(Debug)]
pub struct SidecarSupervisor {
    /// Current lifecycle status of the sidecar.
    pub status: SidecarStatus,
    /// Unix timestamp in seconds of the most recent user request / interaction.
    pub last_activity_secs: u64,
    /// Idle duration threshold in seconds before triggering automatic shutdown.
    pub idle_timeout_secs: u64,
    /// Handle to the spawned child process, if currently running.
    pub child_process: Option<SidecarChild>,
}

impl Default for SidecarSupervisor {
    fn default() -> Self {
        new_sidecar_supervisor(DEFAULT_IDLE_TIMEOUT_SECS)
    }
}

/// Create a new sidecar supervisor with the specified idle timeout in seconds.
///
/// If `idle_timeout_secs` is 0, defaults to [`DEFAULT_IDLE_TIMEOUT_SECS`] (300 seconds).
pub fn new_sidecar_supervisor(idle_timeout_secs: u64) -> SidecarSupervisor {
    let timeout = if idle_timeout_secs == 0 {
        DEFAULT_IDLE_TIMEOUT_SECS
    } else {
        idle_timeout_secs
    };
    SidecarSupervisor {
        status: SidecarStatus::Stopped,
        last_activity_secs: 0,
        idle_timeout_secs: timeout,
        child_process: None,
    }
}

/// Stop the sidecar process and transition status to `Stopped`.
///
/// Drops and reaps the child process handle, reclaiming memory.
pub fn shutdown_sidecar(supervisor: &mut SidecarSupervisor) {
    if let Some(mut child) = supervisor.child_process.take() {
        stop_child(&mut child);
    }
    supervisor.status = SidecarStatus::Stopped;
}

/// Check if the idle timeout has expired, and if so, shut down the child process.
///
/// Returns `true` if an idle shutdown was triggered, `false` otherwise.
pub fn check_idle_shutdown(supervisor: &mut SidecarSupervisor, now_secs: u64) -> bool {
    if supervisor.status == SidecarStatus::Stopped {
        return false;
    }
    if is_idle_expired(supervisor, now_secs) {
        shutdown_sidecar(supervisor);
        true
    } else {
        false
    }
}

/// Periodic supervisor tick routine.
///
/// 1. Inspects the health of the child process if running (transitions to `Failed` if exited).
/// 2. Checks idle timeout and triggers auto-shutdown to reclaim memory if expired.
///
/// Returns `true` if an idle shutdown was executed on this tick.
pub fn supervisor_tick(supervisor: &mut SidecarSupervisor, now_secs: u64) -> bool {
    if supervisor.status == SidecarStatus::Running {
        let dead = supervisor
            .child_process
            .as_mut()
            .is_some_and(|c| !is_child_alive(c));
        if dead {
            supervisor.child_process = None;
            supervisor.status =
                SidecarStatus::Failed("child process exited unexpectedly".to_string());
            return false;
        }
    }
    check_idle_shutdown(supervisor, now_secs)
}

/// Attach a running child process to the supervisor, setting status to `Running`.
pub fn attach_child(supervisor: &mut SidecarSupervisor, child: SidecarChild, now_secs: u64) {
    supervisor.child_process = Some(child);
    supervisor.status = SidecarStatus::Running;
    supervisor.last_activity_secs = now_secs;
}

/// Attach a running process handle to the supervisor, setting status to `Running`.
pub fn attach_process_handle(
    supervisor: &mut SidecarSupervisor,
    handle: SidecarProcessHandle,
    now_secs: u64,
) {
    attach_child(supervisor, SidecarChild::Handle(handle), now_secs);
}

/// Attach a spawned [`crate::sidecar_process::SidecarProcess`] to the supervisor.
pub fn attach_sidecar_process(
    supervisor: &mut SidecarSupervisor,
    process: crate::sidecar_process::SidecarProcess,
    now_secs: u64,
) {
    attach_child(supervisor, SidecarChild::Process(process.child), now_secs);
}

/// Get the current lifecycle status of the sidecar supervisor.
pub fn sidecar_status(supervisor: &SidecarSupervisor) -> &SidecarStatus {
    &supervisor.status
}

/// Check whether the sidecar is currently running and accepting requests.
pub fn is_sidecar_ready(supervisor: &SidecarSupervisor) -> bool {
    supervisor.status == SidecarStatus::Running
}
