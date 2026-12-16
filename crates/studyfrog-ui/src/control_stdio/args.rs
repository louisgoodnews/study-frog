//! The flags of `--control-stdio`: what the command line asks the headless instance to do.

use crate::control_cmd::{ControlPolicy, policy_default};

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ControlArgs {
    /// The vault to open; else the one opened last.
    pub vault: Option<String>,
    /// What requests may change.
    pub policy: ControlPolicy,
    /// Do not serve `run/control.sock`.
    pub no_socket: bool,
    /// Do not run the jobs of `scripts/scripts.toml`.
    pub no_scripts: bool,
    /// Read no standard input: serve the socket (and run the jobs) until the process is ended.
    pub daemon: bool,
}

/// Read the flags after the program name; `--control-stdio` itself is skipped.
pub fn parse_control_args(args: &[String]) -> Result<ControlArgs, String> {
    let mut out = ControlArgs {
        policy: policy_default(),
        ..ControlArgs::default()
    };
    let mut rest = args.iter().filter(|a| *a != "--control-stdio");
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--vault" => out.vault = Some(rest.next().ok_or("--vault needs a folder")?.clone()),
            "--control-read-only" => out.policy.allow_write = false,
            "--control-allow-destructive" => out.policy.allow_destructive = true,
            "--no-control-socket" => out.no_socket = true,
            "--no-scripts" => out.no_scripts = true,
            "--daemon" => out.daemon = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(out)
}
