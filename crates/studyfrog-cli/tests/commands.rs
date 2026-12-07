//! End-to-end: drive the command-line entry point and check exit codes.
//!
//! The logging subscriber and the panic hook are process-wide, so `run` is called from several
//! tests in this one process. Installing them a second time is harmless.

use studyfrog_cli::{greeting, run};

fn args(words: &[&str]) -> Vec<String> {
    std::iter::once("studyfrog")
        .chain(words.iter().copied())
        .map(String::from)
        .collect()
}

#[test]
fn no_command_greets_and_succeeds() {
    assert_eq!(run(args(&[])), 0);
    assert_eq!(greeting(), "Hello, world!");
}

#[test]
fn version_succeeds_in_both_formats() {
    assert_eq!(run(args(&["version"])), 0);
    assert_eq!(run(args(&["--format", "json", "version"])), 0);
}

#[test]
fn an_unknown_command_is_a_usage_error_with_exit_code_two() {
    assert_eq!(run(args(&["explode"])), 2);
}

#[test]
fn a_bad_directive_fails_with_exit_code_one() {
    assert_eq!(run(args(&["log", "parse", "=debug"])), 1);
}

#[test]
fn a_good_directive_succeeds() {
    assert_eq!(run(args(&["log", "parse", "info,my_crate=debug"])), 0);
}

#[test]
fn completions_succeed_for_each_shell() {
    for shell in ["bash", "zsh", "fish"] {
        assert_eq!(run(args(&["completions", shell])), 0, "shell {shell}");
    }
}

#[test]
fn config_show_and_debug_dump_succeed() {
    assert_eq!(run(args(&["config", "show"])), 0);
    assert_eq!(run(args(&["--format", "json", "debug", "dump"])), 0);
}

#[test]
fn debug_check_succeeds_with_the_default_checks() {
    assert_eq!(run(args(&["debug", "check"])), 0);
}

#[test]
fn debug_crashes_succeeds_for_a_missing_directory() {
    let dir = std::env::temp_dir().join("cli-e2e-no-crashes-here");
    let dir = dir.display().to_string();
    assert_eq!(run(args(&["debug", "crashes", "--dir", &dir])), 0);
}
