//! Ending a sidecar or any other process: stdin EOF, then SIGTERM, then SIGKILL.

use std::process::Command;

use crate::sidecar_types::SidecarError;

use super::alive::is_process_alive;
use super::{SidecarProcess, close_stdin};

/// Terminates a sidecar child process gracefully via stdin EOF and signals.
pub fn kill_sidecar_process(process: &mut SidecarProcess) -> Result<(), SidecarError> {
    close_stdin(process);
    if let Ok(Some(_)) = process.child.try_wait() {
        return Ok(());
    }
    let _ = Command::new("kill")
        .args(["-TERM", &process.pid.to_string()])
        .output();
    if let Ok(Some(_)) = process.child.try_wait() {
        return Ok(());
    }
    let _ = process.child.kill();
    let _ = process.child.wait();
    Ok(())
}

/// Terminates any process by PID after attempting SIGTERM then SIGKILL.
pub fn kill_process_by_pid(pid: u32) -> Result<(), SidecarError> {
    if !is_process_alive(pid) {
        return Ok(());
    }
    let _ = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .output();
    if is_process_alive(pid) {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).output();
    }
    Ok(())
}
