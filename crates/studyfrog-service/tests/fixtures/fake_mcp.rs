//! A fake MCP server for the tests (STORY-0121), written in Rust so it runs on every platform. It reads one
//! JSON-RPC message per line on standard input and writes one answer per line on standard output. It offers a
//! read-only tool `lookup` and a tool `save` that says nothing about itself, answers unknown methods with an
//! error, and writes a line that is not JSON before such an error (a client must skip it). Run with the
//! argument `silent` it sleeps and never answers.
//!
//! Each test crate includes this file in its own small binary, so the tests can start it with `env!`.
#![allow(clippy::disallowed_methods)] // the silent mode sleeps on purpose

use std::io::{BufRead, Write};
use std::time::Duration;

const INITIALIZE: &str = r#"{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"fake","version":"0.1"}}"#;
const TOOLS: &str = r#"{"tools":[{"name":"lookup","description":"Find a paper","inputSchema":{"type":"object","properties":{"q":{"type":"string"}}},"annotations":{"readOnlyHint":true}},{"name":"save","description":"Save a citation","inputSchema":{"type":"object"}}]}"#;
const RESOURCES: &str = r#"{"resources":[{"uri":"fake://library","name":"Library"}]}"#;
const PROMPTS: &str = r#"{"prompts":[{"name":"cite"}]}"#;

/// The text between `"key":` and the next `"` or the end of a number after it. Empty when absent.
fn value_after(line: &str, key: &str) -> String {
    let Some(at) = line.find(key) else {
        return String::new();
    };
    let rest = line[at + key.len()..].trim_start_matches('"');
    rest.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// The answer to one request line: the JSON for `result`, or `None` for a notification (no answer).
fn answer(line: &str) -> Option<String> {
    if line.contains("\"notifications/") {
        return None;
    }
    let result = if line.contains("\"initialize\"") {
        INITIALIZE.to_owned()
    } else if line.contains("\"tools/list\"") {
        TOOLS.to_owned()
    } else if line.contains("\"resources/list\"") {
        RESOURCES.to_owned()
    } else if line.contains("\"prompts/list\"") {
        PROMPTS.to_owned()
    } else if line.contains("\"tools/call\"") {
        let tool = value_after(line, "\"name\":");
        format!(r#"{{"content":[{{"type":"text","text":"ran {tool}"}}],"isError":false}}"#)
    } else {
        return Some(format!("fake server: no such method\n{}", error_line(line)));
    };
    Some(format!(
        r#"{{"jsonrpc":"2.0","id":{},"result":{result}}}"#,
        value_after(line, "\"id\":")
    ))
}

/// The JSON-RPC error answer for a method this server does not know.
fn error_line(line: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{},"error":{{"code":-32601,"message":"no such method"}}}}"#,
        value_after(line, "\"id\":")
    )
}

/// Serve on standard input and output until the input closes, or sleep forever-ish in `silent` mode.
pub fn run(args: &[String]) -> std::io::Result<()> {
    if args.iter().any(|a| a == "silent") {
        std::thread::sleep(Duration::from_secs(5));
        return Ok(());
    }
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        if let Some(reply) = answer(&line?) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}
