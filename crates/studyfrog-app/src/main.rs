//! StudyFrog binary entry point.
//!
//! `studyfrog --smoke-frames N` draws N frames and exits (for CI under a virtual display).
//! `studyfrog --screenshot FILE [--screen NAME] [--size WxH] [--theme dark|light|system]` saves a PNG of a screen and exits (`home`, `library`,
//! `rehearse`, `settings`, `help`, `calendar`, `board`, `reports`, `agent`, or `run`, or `stack:<folder>`, or
//! `pdf:<path>[@<zoom>][+pages]`).
//! `studyfrog --frame-times FILE` writes the frame time of each drawn frame to a CSV file on exit (off by default).
//! `studyfrog --print-paths` lists where the application keeps its files, and
//! `studyfrog logs [--tail N] [--follow] [--json]` shows its log, and
//! `studyfrog --mcp [--vault PATH] [--mcp-allow-write] [--mcp-allow-destructive]` serves the vault to AI
//! clients over the Model Context Protocol on standard input and output, or with `--mcp-http 127.0.0.1:PORT` on
//! a local HTTP listener that wants a bearer token.
//! `studyfrog app run [--vault PATH]` runs the same headless loop as a daemon until a signal or `ctl quit`
//! ends it (GAP-008, DEC-0068).
//! `studyfrog --control-stdio [--vault PATH]` runs headless, driven by control requests on standard input, and
//! `studyfrog ctl <command>` sends one to a running instance (`studyfrog ctl help` lists them). The window serves
//! `run/control.sock` unless `--no-control` is given; `--control-read-only` and `--control-allow-destructive`
//! set what requests may change.
//! `studyfrog script run FILE|JOB`, `script list`, `script daemon` and `script install-client` run user scripts
//! (`<app home>/scripts/scripts.toml`; every window and headless instance runs its scheduled and event-bound jobs).

use std::process::ExitCode;

use studyfrog_ui::RunOptions;
use studyfrog_ui::app_shot::Shot;

/// The value after `flag`, if given.
fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == flag)?;
    args.get(at + 1).map(String::as_str)
}

/// Reads the window size from a `--size WxH` argument, or None when it is missing or not a size.
fn size(args: &[String]) -> Option<(f32, f32)> {
    let (w, h) = value(args, "--size")?.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// Builds the run options from the command line arguments and the log handle.
fn options(args: &[String], log: Option<studyfrog_logging::LogHandle>) -> RunOptions {
    RunOptions {
        log,
        smoke_frames: value(args, "--smoke-frames").and_then(|v| v.parse().ok()),
        shot: value(args, "--screenshot").map(|path| Shot {
            path: path.into(),
            screen: value(args, "--screen").map(str::to_owned),
            frames: 0,
            waited: 0,
            theme: value(args, "--theme").and_then(studyfrog_ui::app_shot::theme_arg),
            size: size(args).map(|(w, h)| (w as u32, h as u32)),
        }),
        size: size(args),
        control: control_policy(args),
        frame_times: value(args, "--frame-times").map(std::path::PathBuf::from),
    }
}

/// The control protocol's policy for the window, or `None` when it is not served (also for the
/// smoke and screenshot runs, which must not take the socket of a running instance).
fn control_policy(args: &[String]) -> Option<studyfrog_ui::control_cmd::ControlPolicy> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--no-control") || has("--smoke-frames") || has("--screenshot") {
        return None;
    }
    let mut policy = studyfrog_ui::control_cmd::policy_default();
    policy.allow_write = !has("--control-read-only");
    policy.allow_destructive = has("--control-allow-destructive");
    Some(policy)
}

/// Starts logging to stderr at info level, with scope directives from `STUDYFROG_LOG` (DEC-0023).
/// Logging is optional: when it cannot start, the app runs without it.
fn start_logging() -> Option<studyfrog_logging::Guard> {
    let env = std::env::var("STUDYFROG_LOG").ok();
    let config = studyfrog_logging::apply_env_value(studyfrog_logging::LogConfig::default(), env);
    studyfrog_logging::init(&config)
        .inspect_err(|e| eprintln!("studyfrog: logging is off: {e}"))
        .ok()
}

/// The app entry point: starts logging and runs the command named in the arguments.
fn main() -> ExitCode {
    let logging = start_logging();
    let log = logging.as_ref().map(|g| g.handle.clone());
    let args: Vec<String> = std::env::args().collect();
    if args.iter().skip(1).any(|a| a == "--mcp-http") {
        return ExitCode::from(studyfrog_app::mcp_http::run(&args));
    }
    if let Some(daemon) = studyfrog_app::app_run::daemon_args(&args) {
        return ExitCode::from(studyfrog_ui::control_stdio::run(
            &daemon,
            studyfrog_app::host(),
            log,
        ));
    }
    if args.iter().skip(1).any(|a| a == "--control-stdio") {
        return ExitCode::from(studyfrog_ui::control_stdio::run(
            &args,
            studyfrog_app::host(),
            log,
        ));
    }
    #[cfg(unix)]
    if args.get(1).map(String::as_str) == Some("script") {
        return ExitCode::from(studyfrog_ui::script_cli::run_cli(
            &args[2..],
            studyfrog_app::host,
        ));
    }
    if let Some(code) = studyfrog_ui::cli::run(&args) {
        return ExitCode::from(code);
    }
    match studyfrog_ui::run_with(options(&args, log), studyfrog_app::host()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("studyfrog: {e}");
            ExitCode::FAILURE
        }
    }
}
