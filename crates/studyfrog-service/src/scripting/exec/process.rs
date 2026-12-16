//! Starts a script, waits for it up to its timeout, kills it when it runs over, and collects its output.

use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use super::limits::OUTPUT_GRACE;
use super::output::{drain, text};
use super::types::{ScriptOutcome, ScriptRun};

/// Kill the child and, on Unix, the process group it leads (programs it started).
fn kill_all(child: &mut Child) {
    #[cfg(unix)]
    {
        let group = format!("-{}", child.id());
        let _ = Command::new("kill").args(["-KILL", "--", &group]).status();
    }
    let _ = child.kill();
}

/// Wait for the child until `timeout`, looking every `pause`; true when it had to be killed.
fn wait_or_kill(child: &mut Child, timeout: Duration, started: Instant, pause: &dyn Fn()) -> bool {
    loop {
        if let Ok(Some(_)) | Err(_) = child.try_wait() {
            return false;
        }
        if started.elapsed() >= timeout {
            kill_all(child);
            return true;
        }
        pause();
    }
}

/// Start `run`, wait for it (killing it at its timeout) and collect what it printed.
pub fn run_script(run: &ScriptRun, pause: &dyn Fn()) -> ScriptOutcome {
    let started = Instant::now();
    let mut cmd = Command::new(&run.program);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    let spawned = cmd
        .args(&run.args)
        .current_dir(&run.cwd)
        .envs(run.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            return ScriptOutcome {
                spawn_error: Some(format!("{}: {e}", run.program)),
                ..ScriptOutcome::default()
            };
        }
    };
    let (done, ended) = channel();
    let out = drain(child.stdout.take(), done.clone());
    let err = drain(child.stderr.take(), done);
    let timed_out = wait_or_kill(&mut child, run.timeout, started, pause);
    let status = child.wait().ok();
    for _ in 0..2 {
        // Programs the script left running may hold its output open: wait a moment, not forever.
        let _ = ended.recv_timeout(OUTPUT_GRACE);
    }
    ScriptOutcome {
        code: status.and_then(|s| s.code()).filter(|_| !timed_out),
        timed_out,
        spawn_error: None,
        stdout: text(&out),
        stderr: text(&err),
        millis: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    }
}
