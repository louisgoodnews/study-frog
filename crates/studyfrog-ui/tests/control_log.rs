#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `log` control command (DEC-0048): parsing, the answers, and the rules it changes.

mod common;
mod control_common;

use control_common::*;
use studyfrog_logging::{LevelFilter, LogHandle, ScopeFilter};
use studyfrog_ui::control_cmd::Command;
use studyfrog_ui::control_log::{LogCmd, directives_text, log_reply};
use studyfrog_ui::control_parse::parse_request;

fn fresh_handle() -> LogHandle {
    studyfrog_logging::open(ScopeFilter {
        rules: Vec::new(),
        default: LevelFilter::INFO,
    })
}

fn answer_of(handle: Option<&LogHandle>, scoped: bool, line: &str) -> Value {
    let Command::Log(cmd) = parse_request(line).unwrap().cmd else {
        panic!("{line} is not a log command");
    };
    serde_json::from_str(&log_reply(handle, scoped, &json!(1), &cmd)).unwrap()
}

#[test]
fn log_words_parse_to_show_and_set() {
    assert_eq!(
        parse_request("log show").unwrap().cmd,
        Command::Log(LogCmd::Show)
    );
    let set = parse_request("log set info,studyfrog_ui::app=debug").unwrap();
    assert_eq!(
        set.cmd,
        Command::Log(LogCmd::Set("info,studyfrog_ui::app=debug".into()))
    );
    let quoted = parse_request(r#"log set "warn,studyfrog_ui=trace""#).unwrap();
    assert_eq!(
        quoted.cmd,
        Command::Log(LogCmd::Set("warn,studyfrog_ui=trace".into()))
    );
}

#[test]
fn malformed_log_requests_name_the_usage() {
    for line in [
        "log",
        "log set",
        "log set \"  \"",
        "log show now",
        "log tune debug",
    ] {
        let why = parse_request(line).unwrap_err().1;
        assert!(why.contains("log show"), "{line}: {why}");
    }
}

#[test]
fn show_lists_the_rules_in_force_as_directives() {
    let h = fresh_handle();
    let set = answer_of(
        Some(&h),
        false,
        "log set info,studyfrog_ui::app=debug,studyfrog_ui=warn,src/x.rs=trace",
    );
    assert_eq!(set["ok"], true, "{set}");
    assert_eq!(
        set["result"]["directives"],
        "info,studyfrog_ui::app=debug,studyfrog_ui=warn,file:src/x.rs=trace"
    );
    let shown = answer_of(Some(&h), false, "log show");
    assert_eq!(shown["result"], set["result"]);
}

#[test]
fn a_bad_directive_is_refused_and_the_rules_stay() {
    let h = fresh_handle();
    answer_of(Some(&h), false, "log set debug");
    let bad = answer_of(Some(&h), false, "log set info,studyfrog_ui=loud");
    assert_eq!(bad["ok"], false, "{bad}");
    assert!(bad["error"].as_str().unwrap().contains("loud"), "{bad}");
    let shown = answer_of(Some(&h), false, "log show");
    assert_eq!(shown["result"]["directives"], "debug");
}

#[test]
fn a_script_socket_and_a_headless_instance_without_logging_are_refused() {
    let h = fresh_handle();
    let scoped = answer_of(Some(&h), true, "log set debug");
    assert_eq!(scoped["ok"], false);
    assert!(scoped["error"].as_str().unwrap().contains("script"));
    let none = answer_of(None, false, "log show");
    assert_eq!(none["ok"], false);
    assert!(none["error"].as_str().unwrap().contains("did not start"));
}

#[test]
fn directives_text_writes_each_scope_as_it_is_parsed() {
    let rules = studyfrog_logging::parse_directives("trace,my-crate=error,a::b=off").unwrap();
    assert_eq!(directives_text(&rules), "trace,my_crate=error,a::b=off");
}

#[test]
fn a_connection_changes_the_rules_for_the_following_lines() {
    let logs = temp_dir("log-conn-logs");
    let (inbox, _jobs) = channel();
    let mut ctx = conn_ctx(inbox, &logs.path, || {});
    let h = fresh_handle();
    ctx.log = Some(h.clone());
    let written = Arc::new(Mutex::new(Vec::new()));
    let out: SharedOut = Arc::new(Mutex::new(Box::new(Buf(written.clone()))));
    serve_connection(&ctx, Cursor::new("log set debug\nlog show\n"), &out);
    let got = lines(&String::from_utf8(written.lock().unwrap().clone()).unwrap());
    assert_eq!(got[1]["result"]["directives"], "debug", "{got:#?}");
    assert_eq!(studyfrog_logging::current_rules(&h).len(), 1);
}
