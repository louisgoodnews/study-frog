//! Command-line access to the application files: `--print-paths` and `logs [--tail N]`.
//! Both read the files only; they never open the window.

use crate::runtime::home_layout_from_env;
use studyfrog_config::home::{HomeLayout, log_files};
use studyfrog_service::logs::tail;

/// Lines shown by `logs` when no `--tail` is given.
pub const DEFAULT_TAIL: usize = 50;

/// The folders and log files, one per line.
pub fn paths_text(layout: &HomeLayout) -> String {
    let files = log_files(layout);
    [
        ("root", layout.root.as_path()),
        ("config", layout.config.as_path()),
        ("logs", layout.logs.as_path()),
        ("console log", files.jsonl.as_path()),
        ("text log", files.text.as_path()),
        ("models", layout.models.as_path()),
        ("run", layout.run.as_path()),
    ]
    .iter()
    .map(|(name, path)| format!("{name}: {}", path.display()))
    .collect::<Vec<_>>()
    .join("\n")
}

/// The number after `--tail`, else [`DEFAULT_TAIL`].
pub fn tail_arg(args: &[String]) -> usize {
    args.iter()
        .position(|a| a == "--tail")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_TAIL)
}

/// Run the command if `args` names one. Returns the exit code, or `None` to start the window.
pub fn run(args: &[String]) -> Option<std::process::ExitCode> {
    let wants_paths = args.iter().any(|a| a == "--print-paths");
    let wants_logs = args.get(1).is_some_and(|a| a == "logs");
    if !wants_paths && !wants_logs {
        return None;
    }
    let Some(layout) = home_layout_from_env() else {
        eprintln!("studyfrog: no home directory is known");
        return Some(std::process::ExitCode::FAILURE);
    };
    if wants_paths {
        println!("{}", paths_text(&layout));
        return Some(std::process::ExitCode::SUCCESS);
    }
    match tail(&log_files(&layout).jsonl, tail_arg(args)) {
        Ok(lines) => {
            lines.iter().for_each(|l| println!("{l}"));
            Some(std::process::ExitCode::SUCCESS)
        }
        Err(e) => {
            eprintln!("studyfrog: cannot read the console log: {e}");
            Some(std::process::ExitCode::FAILURE)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use studyfrog_config::home::home_layout;

    #[test]
    fn paths_text_lists_every_folder_and_both_logs() {
        let text = paths_text(&home_layout(Path::new("/h/studyfrog")));
        assert!(text.contains("console log: /h/studyfrog/logs/console.jsonl"));
        assert!(text.contains("text log: /h/studyfrog/logs/studyfrog.log"));
        assert!(text.contains("config: /h/studyfrog/config"));
    }

    #[test]
    fn tail_argument_defaults_and_parses() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(tail_arg(&args(&["studyfrog", "logs"])), DEFAULT_TAIL);
        assert_eq!(tail_arg(&args(&["studyfrog", "logs", "--tail", "7"])), 7);
        assert_eq!(
            tail_arg(&args(&["studyfrog", "logs", "--tail", "x"])),
            DEFAULT_TAIL
        );
    }
}
