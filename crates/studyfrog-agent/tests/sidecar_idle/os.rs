//! The supervisor with real operating-system child processes: they are killed and reaped on shutdown,
//! and an unexpected exit is noticed.
//!
//! The child processes are this test binary running the `os::helper_child` test with an environment
//! variable that selects the behaviour. This needs no operating-system tools (`sleep`, `true`, `kill`),
//! so the tests run the same on every platform.
#![allow(clippy::expect_used)] // tests may panic on failure

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use studyfrog_agent::sidecar_supervisor::{
    SidecarChild, attach_child, check_idle_shutdown, new_sidecar_supervisor, sidecar_status,
    supervisor_tick,
};
use studyfrog_agent::sidecar_types::SidecarStatus;

const HELPER_MODE: &str = "STUDYFROG_SIDECAR_TEST_HELPER";

/// Spawn this test binary to run `os::helper_child` in the given mode.
fn spawn_helper(mode: &str) -> Child {
    let exe = std::env::current_exe().expect("test binary path");
    Command::new(exe)
        .args(["--exact", "os::helper_child", "--test-threads=1"])
        .env(HELPER_MODE, mode)
        .stdout(Stdio::null())
        .spawn()
        .expect("failed to spawn the test helper")
}

/// The body of the helper child. Run normally it does nothing; spawned by `spawn_helper` it sleeps or exits.
#[test]
#[allow(clippy::disallowed_methods)]
fn helper_child() {
    match std::env::var(HELPER_MODE).as_deref() {
        Ok("sleep") => std::thread::sleep(Duration::from_secs(60)),
        Ok("exit") => {}
        _ => {}
    }
}

#[test]
fn real_os_child_process_killed_and_reaped_on_idle_shutdown() {
    // A long-running real OS child process: the helper sleeps for 60 seconds.
    let child = spawn_helper("sleep");
    #[cfg(unix)]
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

    // On Unix, signal 0 checks that the OS process has gone. Windows has no such check without an
    // extra crate, so there only the supervisor's own state is verified above.
    #[cfg(unix)]
    {
        let proc_status = Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status();
        assert!(
            proc_status.map_or(true, |s| !s.success()),
            "Child process {pid} was not killed/reaped on idle auto-shutdown"
        );
    }
}

#[test]
#[allow(clippy::disallowed_methods)]
fn supervisor_tick_detects_unexpected_child_exit() {
    // A child that exits at once. Wait for it to exit rather than sleeping a fixed time,
    // since process start-up can be slow.
    let mut child = spawn_helper("exit");
    child.wait().expect("failed to wait for the helper");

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
