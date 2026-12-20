//! The headless instance a `studyfrog script run` starts when no instance answers, and the check that one does.

use std::path::Path;
use std::process::{Child, Command, Stdio};

use studyfrog_config::paths::AppPaths;
use studyfrog_service::scripting::config::Access;

use crate::script_runner::child_pause;

/// True when a control socket at `socket` accepts a connection, so an instance is already running.
#[cfg(unix)]
pub(super) fn answers(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

/// A headless instance for the run, serving `run/control.sock` with the access as its policy.
pub(super) fn start_headless(p: &AppPaths, access: Access) -> Result<Child, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.args(["--control-stdio", "--no-scripts"]);
    match access {
        Access::Read => {
            cmd.arg("--control-read-only");
        }
        Access::Write => {}
        Access::Destructive => {
            cmd.arg("--control-allow-destructive");
        }
    }
    let child = cmd
        .env("STUDYFROG_HOME", &p.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| e.to_string())?;
    let meta = p.run.join(crate::control_socket::META_FILE);
    for _ in 0..400 {
        if meta.exists() {
            return Ok(child);
        }
        child_pause();
    }
    Err("the headless instance did not start its control socket".into())
}
