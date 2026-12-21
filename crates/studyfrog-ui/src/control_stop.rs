//! Stops the headless daemon cleanly when the process is asked to end (GAP-008, DEC-0068).

use std::sync::mpsc::Sender;

#[cfg(unix)]
use signal_hook::consts::{SIGINT, SIGTERM};
#[cfg(unix)]
use signal_hook::iterator::Signals;

use serde_json::json;

use crate::control_cmd::{ControlPolicy, Request, allowed};
use crate::control_conn::Job;
use crate::control_reply::{err_line, ok_line};

/// Announces the daemon and arranges for SIGINT or SIGTERM to end it. Without the handler the daemon still
/// runs until it is killed, so a failure to install it is reported rather than fatal.
pub fn serve_until_signal(inbox: Sender<Job>) {
    match quit_on_signal(inbox) {
        Ok(()) => {
            eprintln!("studyfrog: serving the control socket and running scripts until ended")
        }
        Err(e) => {
            eprintln!("studyfrog: cannot catch SIGINT or SIGTERM ({e}); serving until killed")
        }
    }
}

/// Sends `Job::Quit` to the engine when SIGINT or SIGTERM arrives, so the daemon ends its loop and
/// returns instead of being killed mid-write. Returns an error when the signal handlers cannot be set.
#[cfg(unix)]
pub fn quit_on_signal(inbox: Sender<Job>) -> std::io::Result<()> {
    let mut signals = Signals::new([SIGINT, SIGTERM])?;
    std::thread::spawn(move || {
        if signals.forever().next().is_some() {
            let _ = inbox.send(Job::Quit);
        }
    });
    Ok(())
}

/// Off Unix there are no SIGINT or SIGTERM handlers here, so the error tells the caller to serve until killed.
#[cfg(not(unix))]
pub fn quit_on_signal(inbox: Sender<Job>) -> std::io::Result<()> {
    drop(inbox);
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "signal handlers are not available on this platform",
    ))
}

/// The answer to `quit` and whether the run loop should now end. A request the policy refuses (for
/// example under `--control-read-only`) is answered with its error, and the instance keeps running.
pub fn quit_answer(policy: &ControlPolicy, req: &Request) -> (String, bool) {
    match allowed(policy, &req.cmd) {
        Ok(()) => (ok_line(&req.id, json!({"stopping": true})), true),
        Err(why) => (err_line(&req.id, &why), false),
    }
}
