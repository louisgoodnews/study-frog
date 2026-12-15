#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The real `studyfrog app run` daemon (`--control-stdio --daemon`) in an isolated home: it serves
//! until SIGINT or SIGTERM, then exits 0 within a bounded time and removes its control file (GAP-008).
#![cfg(unix)]

mod bin_common;

use std::io::{BufRead, BufReader};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use bin_common::*;

/// Seconds a daemon may take to report that it is serving.
const READY_SECS: u64 = 20;
/// Seconds a daemon may take to exit after its signal.
const EXIT_SECS: u64 = 10;
/// The standard error line printed once the signal handlers are installed.
const READY_LINE: &str = "serving the control socket";

/// Start `studyfrog app run` in `home`, and wait until it reports that it is serving. The receiver
/// yields the daemon's later standard error lines; a reader thread drains them so the pipe never fills.
fn start_daemon(home: &Path) -> (Child, Receiver<String>) {
    let mut child = Command::new(BIN)
        .args(["app", "run"])
        .env("STUDYFROG_HOME", home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    wait_for_line(&rx, READY_LINE, READY_SECS);
    (child, rx)
}

/// Wait up to `secs` for a line containing `needle`. Panics when none arrives in time.
fn wait_for_line(rx: &Receiver<String>, needle: &str, secs: u64) {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(line) if line.contains(needle) => return,
            Ok(_) => {}
            Err(_) => panic!("no line containing {needle:?} within {secs}s"),
        }
    }
}

/// Send the signal named `signal` (`INT`, `TERM`) to `child`, through the shell's own `kill`.
fn send_signal(child: &Child, signal: &str) {
    let status = Command::new("sh")
        .arg("-c")
        .arg(format!("kill -{signal} {}", child.id()))
        .status()
        .unwrap();
    assert!(status.success(), "could not send SIG{signal}");
}

/// Poll `child` until it exits, for at most `secs`. Kills it and panics when it does not exit in time.
fn wait_exit(child: &mut Child, secs: u64) -> std::process::ExitStatus {
    for _ in 0..secs * 20 {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        pause(50);
    }
    let _ = child.kill();
    panic!(
        "daemon {} did not exit within {secs}s of its signal",
        child.id()
    );
}

/// Start a daemon in a fresh home, check it keeps running, send `signal`, and check that it exits 0
/// in time and removes `run/control.json`, which only a clean return from the run loop does.
fn stops_on_signal(signal: &str, label: &str) {
    let home = dir(label);
    let (mut child, _rx) = start_daemon(&home);
    pause(200);
    assert!(
        child.try_wait().unwrap().is_none(),
        "daemon ended before any signal"
    );
    send_signal(&child, signal);
    let status = wait_exit(&mut child, EXIT_SECS);
    assert!(status.success(), "daemon exited {status} after SIG{signal}");
    assert!(
        !home.join("run/control.json").exists(),
        "control file left behind after SIG{signal}"
    );
}

#[test]
fn daemon_exits_cleanly_on_sigint() {
    stops_on_signal("INT", "daemon-sigint");
}

#[test]
fn daemon_exits_cleanly_on_sigterm() {
    stops_on_signal("TERM", "daemon-sigterm");
}
