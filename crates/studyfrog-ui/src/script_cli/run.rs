//! The `studyfrog script run` command: pick the route to an instance, launch the script and report its outcome.

use studyfrog_config::paths::AppPaths;
use studyfrog_service::scripting::exec::{ScriptOutcome, succeeded};

use super::args::parse_run_args;
use super::headless::{answers, start_headless};
use super::launch::launch_for;
use crate::script_launch::{Route, launch};
use crate::script_runner::{child_pause, load_config, wall_ms};

/// The exit code of a script outcome: 0 when it succeeded, else the script's own code or 1.
fn exit_code(o: &ScriptOutcome) -> u8 {
    if succeeded(o) {
        return 0;
    }
    o.code
        .and_then(|c| u8::try_from(c).ok())
        .filter(|c| *c != 0)
        .unwrap_or(1)
}

/// Run the `script run` words against an instance, print the output and return the exit code.
pub(super) fn run(p: &AppPaths, words: &[String]) -> Result<u8, String> {
    let a = parse_run_args(words)?;
    let l = launch_for(p, &a);
    let cfg = load_config(&p.scripts);
    let socket = p.run.join(crate::control_socket::SOCKET_FILE);
    let (route, mut child) = if answers(&socket) {
        (Route::Proxy(socket), None)
    } else {
        (Route::Direct(socket), Some(start_headless(p, l.access)?))
    };
    let o = launch(p, &cfg.python, &l, &route, &child_pause, wall_ms());
    if let Some(c) = child.as_mut() {
        drop(c.stdin.take());
        let _ = c.wait();
    }
    print!("{}", o.stdout);
    eprint!("{}", o.stderr);
    if !succeeded(&o) {
        eprintln!(
            "studyfrog script: {}",
            studyfrog_service::scripting::log::outcome_line(&l.job, &o)
        );
    }
    Ok(exit_code(&o))
}
