//! The child process the supervisor holds: a real OS process or a handle, and how to check and stop it.

use std::process::Child;

use crate::sidecar_types::SidecarProcessHandle;

/// Child process handle abstraction supporting real OS child processes and mock handles.
#[derive(Debug)]
pub enum SidecarChild {
    /// Live operating system process spawned via `std::process::Command`.
    Process(Child),
    /// Lightweight handle or mock process descriptor for tests / external supervision.
    Handle(SidecarProcessHandle),
}

impl From<Child> for SidecarChild {
    fn from(child: Child) -> Self {
        SidecarChild::Process(child)
    }
}

impl From<SidecarProcessHandle> for SidecarChild {
    fn from(handle: SidecarProcessHandle) -> Self {
        SidecarChild::Handle(handle)
    }
}

impl From<crate::sidecar_process::SidecarProcess> for SidecarChild {
    fn from(process: crate::sidecar_process::SidecarProcess) -> Self {
        SidecarChild::Process(process.child)
    }
}

/// Check whether the child process is currently alive and executing.
pub fn is_child_alive(child: &mut SidecarChild) -> bool {
    match child {
        SidecarChild::Process(p) => matches!(p.try_wait(), Ok(None)),
        SidecarChild::Handle(_) => true,
    }
}

/// Terminate the child process and reap its exit status to avoid zombie processes.
pub fn stop_child(child: &mut SidecarChild) {
    match child {
        SidecarChild::Process(p) => {
            let _ = p.kill();
            let _ = p.wait();
        }
        SidecarChild::Handle(_) => {}
    }
}
