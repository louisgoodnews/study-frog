//! Whether an OS process is alive: `tasklist` on Windows, `/proc` or `kill -0` elsewhere.

use std::process::Command;

/// Checks whether an arbitrary OS process PID is currently alive without zombie status.
pub fn is_process_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        windows_process_listed(pid)
    }
    #[cfg(not(windows))]
    {
        unix_process_alive(pid)
    }
}

/// Windows has no zombie state: a running PID is listed by `tasklist`, and a PID that is not running is reported
/// as an INFO line that does not contain it.
#[cfg(windows)]
fn windows_process_listed(pid: u32) -> bool {
    let pid_text = pid.to_string();
    Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid_text}"), "/NH"])
        .output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .split_whitespace()
                .any(|word| word == pid_text)
        })
        .unwrap_or(false)
}

/// Unix: `/proc` where it exists (checking the zombie state), else `kill -0`.
#[cfg(not(windows))]
fn unix_process_alive(pid: u32) -> bool {
    let proc_path = std::path::Path::new("/proc").join(pid.to_string());
    if proc_path.exists() {
        if let Ok(status) = std::fs::read_to_string(proc_path.join("status")) {
            for line in status.lines() {
                if let Some(state) = line.strip_prefix("State:") {
                    if state.trim().starts_with('Z') {
                        return false;
                    }
                    break;
                }
            }
        }
        return true;
    }
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}
