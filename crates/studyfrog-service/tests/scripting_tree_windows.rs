//! A script over its timeout is killed with the programs it started, on Windows (EPIC-090). The Unix
//! counterpart is in `scripting_exec.rs`. Written without a Windows run: see the epic notes.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::time::Duration;

use studyfrog_service::scripting::exec::{ScriptRun, run_script};

fn pause() {
    let (_tx, rx) = std::sync::mpsc::channel::<()>();
    let _ = rx.recv_timeout(Duration::from_millis(10));
}

#[test]
fn a_script_over_its_timeout_is_killed_with_the_program_it_started() {
    let run = ScriptRun {
        program: "cmd".into(),
        args: vec![
            "/C".into(),
            "echo begun & ping -n 30 127.0.0.1 > nul".into(),
        ],
        cwd: std::env::temp_dir(),
        env: Vec::new(),
        timeout: Duration::from_millis(1_000),
    };
    let started = std::time::Instant::now();
    let o = run_script(&run, &pause);
    assert!(o.timed_out, "{o:?}");
    assert_eq!(o.code, None);
    assert!(o.stdout.contains("begun"), "{o:?}");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "not waited for the ping"
    );
}
