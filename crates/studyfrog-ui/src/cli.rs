//! Command-line access to the application's own files: `--print-paths` lists where they are and
//! `logs [--tail N] [--follow] [--json]` shows the application log, and `ctl <command>` sends a
//! control request to a running instance.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

use studyfrog_config::paths::{AppPaths, LOG_JSON_FILE, LOG_TEXT_FILE};
use studyfrog_service::logging::tail_lines;

use crate::runtime::paths;

/// Lines shown by `logs` when `--tail` is not given.
const DEFAULT_TAIL: usize = 50;

/// What `logs` was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogsArgs {
    /// How many of the last lines to show first.
    pub tail: usize,
    /// Keep running and show lines as they are written.
    pub follow: bool,
    /// Show the JSON Lines log instead of the text log.
    pub json: bool,
}

/// Read the arguments after `logs`.
pub fn parse_logs_args(args: &[String]) -> Result<LogsArgs, String> {
    let mut out = LogsArgs {
        tail: DEFAULT_TAIL,
        follow: false,
        json: false,
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--follow" => out.follow = true,
            "--json" => out.json = true,
            "--tail" => {
                let n = rest.next().ok_or("--tail needs a number")?;
                out.tail = n.parse().map_err(|_| format!("--tail {n}: not a number"))?;
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(out)
}

/// The application's directories and log files, one per line.
pub fn paths_report(p: &AppPaths) -> String {
    let rows = [
        ("home", p.root.clone()),
        ("config", p.config.clone()),
        ("profiles", p.profiles.clone()),
        ("models", p.models.clone()),
        ("run", p.run.clone()),
        ("scripts", p.scripts.clone()),
        ("logs", p.logs.clone()),
        ("text log", p.logs.join(LOG_TEXT_FILE)),
        ("json log", p.logs.join(LOG_JSON_FILE)),
    ];
    rows.iter()
        .map(|(name, path)| format!("{name:<9} {}\n", path.display()))
        .collect()
}

/// What was written to `path` after the first `seen` bytes, and the size read up to. A log that
/// became smaller was rotated, so it is read again from its start.
pub(crate) fn read_new(path: &Path, seen: u64) -> io::Result<(Vec<u8>, u64)> {
    let len = fs::metadata(path).map_or(0, |m| m.len());
    let from = if len < seen { 0 } else { seen };
    if len == from {
        return Ok((Vec::new(), len));
    }
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(from))?;
    let mut added = Vec::new();
    file.read_to_end(&mut added)?;
    let end = from + added.len() as u64;
    Ok((added, end))
}

/// Wait before looking at the log again. The one place this command blocks: it is a command-line
/// edge, not domain code, so it is passed to `follow` rather than called inside it.
#[allow(clippy::disallowed_methods)]
pub(crate) fn pause() {
    std::thread::sleep(Duration::from_millis(500));
}

/// Print what is written to `path` after the first `seen` bytes, forever.
fn follow(path: &Path, mut seen: u64, wait: fn()) -> io::Result<()> {
    loop {
        wait();
        let (added, end) = read_new(path, seen)?;
        print!("{}", String::from_utf8_lossy(&added));
        seen = end;
    }
}

/// Prints the console log lines of the app, as JSON when requested.
fn show_logs(p: &AppPaths, args: LogsArgs) -> io::Result<()> {
    let name = if args.json {
        LOG_JSON_FILE
    } else {
        LOG_TEXT_FILE
    };
    let path = p.logs.join(name);
    for line in tail_lines(&path, args.tail)? {
        println!("{line}");
    }
    if args.follow {
        follow(&path, fs::metadata(&path).map_or(0, |m| m.len()), pause)?;
    }
    Ok(())
}

/// Runs the logs command and returns its exit code.
fn logs(args: &[String]) -> u8 {
    let result = parse_logs_args(args)
        .map_err(|e| e.to_string())
        .and_then(|a| {
            let p = paths().ok_or("no home directory is known")?;
            show_logs(&p, a).map_err(|e| e.to_string())
        });
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("studyfrog logs: {e}");
            1
        }
    }
}

/// Prints the app's storage paths and returns its exit code.
fn print_paths() -> u8 {
    match paths() {
        Some(p) => {
            print!("{}", paths_report(&p));
            0
        }
        None => {
            eprintln!("studyfrog: no home directory is known");
            1
        }
    }
}

/// Run the command in `args` (the program name first) if it is one of ours; `None` means open the
/// window as usual.
pub fn run(args: &[String]) -> Option<u8> {
    if args.iter().skip(1).any(|a| a == "--mcp") {
        return Some(crate::mcp_stdio::run(args));
    }
    match args.get(1).map(String::as_str) {
        Some("--print-paths") => Some(print_paths()),
        Some("logs") => Some(logs(&args[2..])),
        Some("ctl") => Some(crate::control_client::run(&args[2..])),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
