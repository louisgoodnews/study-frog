//! `repo-lint impls <root>` and `repo-lint bench-compare <base.ns> <new.ns>`.
//! Planning checks live in `scripts/planning/planning.py`.
//! Prints `path:line: message` and exits 1 on any finding.

mod bench_compare;
mod files;
mod impls;

use std::path::Path;
use std::process::ExitCode;

/// The repo-lint entry point: runs the impls or bench-compare command named in the arguments.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("bench-compare") {
        return run_bench_compare(&args[1..]);
    }
    let lines = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["impls", root] => run_impls(Path::new(root)),
        _ => return usage(),
    };
    report(&lines)
}

/// Runs the impl check over every Rust file under a root and returns the report lines.
fn run_impls(root: &Path) -> Vec<String> {
    files::find_files(root, "rs")
        .iter()
        .flat_map(|path| {
            impls::check_file(path)
                .into_iter()
                .map(|f| format!("{}:{}: {}", path.display(), f.line, f.message))
        })
        .collect()
}

/// Prints each line of a report and returns the exit code for it.
fn report(lines: &[String]) -> ExitCode {
    lines.iter().for_each(|l| println!("{l}"));
    if lines.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Exit 0 for no change or an improvement, 1 for a regression, 2 for bad input.
fn run_bench_compare(args: &[String]) -> ExitCode {
    let [base, new] = args else {
        return usage();
    };
    match bench_compare::run(Path::new(base), Path::new(new)) {
        Ok(c) => {
            println!("{}", bench_compare::format_line(&c));
            if c.verdict == bench_compare::Verdict::Regression {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("bench-compare: {e}");
            ExitCode::from(2)
        }
    }
}

/// Prints the usage message and returns a failure exit code.
fn usage() -> ExitCode {
    eprintln!("usage: repo-lint impls <root> | bench-compare <base.ns> <new.ns>");
    ExitCode::from(2)
}
