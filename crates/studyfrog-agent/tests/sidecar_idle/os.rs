//! The supervisor with real operating-system child processes: they are killed and reaped on shutdown,
//! and an unexpected exit is noticed.

use std::process::Command;

use studyfrog_agent::sidecar_supervisor::{
    SidecarChild, attach_child, check_idle_shutdown, new_sidecar_supervisor, sidecar_status,
    supervisor_tick,
};
use studyfrog_agent::sidecar_types::SidecarStatus;

#[test]
fn real_os_child_process_killed_and_reaped_on_idle_shutdown() {
    // Spawn a long-running real OS child process (sleep 60)
    let child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("failed to spawn test sleep process");
    let pid = child.id();

    let mut supervisor = new_sidecar_supervisor(300);
    attach_child(&mut supervisor, SidecarChild::Process(child), 1_000);

    assert_eq!(*sidecar_status(&supervisor), SidecarStatus::Running);
    assert!(supervisor.child_process.is_some());

    // Before 5 minutes, process stays running
    let shut = check_idle_shutdown(&mut supervisor, 1_250);
    assert!(!shut);
    assert_eq!(*sidecar_status(&supervisor), SidecarStatus::Running);

    // Exactly at 5 minutes (300s), check_idle_shutdown triggers
    let shut = check_idle_shutdown(&mut supervisor, 1_300);
    assert!(shut);
    assert_eq!(*sidecar_status(&supervisor), SidecarStatus::Stopped);
    assert!(supervisor.child_process.is_none());

    // Verify OS process has been killed and reaped
    // In Linux, sending signal 0 via kill check confirms process is gone
    let proc_status = Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status();
    assert!(
        proc_status.map_or(true, |s| !s.success()),
        "Child process {pid} was not killed/reaped on idle auto-shutdown"
    );
}

#[test]
#[allow(clippy::disallowed_methods)]
fn supervisor_tick_detects_unexpected_child_exit() {
    // Spawn a process that exits immediately. Wait for it to exit rather than sleeping a fixed
    // time: `true` is a Git-for-Windows binary whose start-up can take well over 50 ms.
    let mut child = Command::new("true").spawn().expect("failed to spawn true");
    child.wait().expect("failed to wait for true");

    let mut supervisor = new_sidecar_supervisor(300);
    attach_child(&mut supervisor, SidecarChild::Process(child), 1_000);

    // Tick before idle timeout detects child exit and transitions to Failed
    let shut = supervisor_tick(&mut supervisor, 1_050);
    assert!(!shut);
    assert!(matches!(
        sidecar_status(&supervisor),
        SidecarStatus::Failed(_)
    ));
    assert!(supervisor.child_process.is_none());
}
