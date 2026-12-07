//! Tests of a sidecar process's lifecycle: the stdin watchdog and the kill.

use studyfrog_agent::sidecar_process::{
    close_stdin, is_process_alive, is_sidecar_process_alive, kill_sidecar_process,
    spawn_sidecar_process, wait_for_process_exit,
};
use studyfrog_agent::sidecar_types::new_sidecar_config;

use super::support::port_probe_guard;

#[test]
fn test_stdin_watchdog_termination() {
    let _guard = port_probe_guard();
    let mut cfg = new_sidecar_config("cat", "");
    cfg.pass_server_args = false;

    let mut proc = spawn_sidecar_process(&cfg).expect("failed to spawn cat");
    assert!(proc.pid > 0);
    assert!(proc.port > 0);
    assert!(is_sidecar_process_alive(&mut proc));
    assert!(is_process_alive(proc.pid));

    // Stdin watchdog: closing stdin delivers EOF, causing cat to terminate cleanly.
    assert!(close_stdin(&mut proc));

    let exit_status = wait_for_process_exit(&mut proc).expect("wait failed");

    assert!(exit_status.success());
    assert!(!is_sidecar_process_alive(&mut proc));
}

#[test]
fn test_sidecar_process_kill() {
    let _guard = port_probe_guard();
    let mut cfg = new_sidecar_config("sleep", "");
    cfg.pass_server_args = false;
    cfg.extra_args = vec!["60".to_string()];

    let mut proc = spawn_sidecar_process(&cfg).expect("failed to spawn sleep");
    let pid = proc.pid;
    assert!(is_sidecar_process_alive(&mut proc));
    assert!(is_process_alive(pid));

    kill_sidecar_process(&mut proc).expect("failed to kill process");
    assert!(!is_sidecar_process_alive(&mut proc));
    assert!(!is_process_alive(pid));
}
