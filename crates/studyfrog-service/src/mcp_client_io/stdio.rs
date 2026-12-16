//! The stdio transport for an MCP server: a program started with its standard input and output as the channel.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use studyfrog_agent::mcp_client::{client_request, response_for};

/// A running server program.
pub struct StdioLink {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
    timeout: Duration,
}

/// Start the program; its standard error is discarded.
pub fn stdio_open(command: &str, args: &[String], timeout: Duration) -> Result<StdioLink, String> {
    let mut child = Command::new(command)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {command}: {e}"))?;
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        return Err(format!("cannot talk to {command}"));
    };
    let (tx, lines) = channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    Ok(StdioLink {
        child,
        stdin,
        lines,
        next_id: 1,
        timeout,
    })
}

/// Writes one line to the server's standard input and flushes it.
pub(super) fn send_line(link: &mut StdioLink, line: &str) -> Result<(), String> {
    writeln!(link.stdin, "{line}")
        .and_then(|()| link.stdin.flush())
        .map_err(|e| format!("the server stopped listening: {e}"))
}

/// The answer to request `id`; lines that are not that answer (logs, notifications) are skipped.
fn wait_for(link: &StdioLink, id: u64) -> Result<Value, String> {
    let end = Instant::now() + link.timeout;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let line = match link.lines.recv_timeout(left) {
            Ok(line) => line,
            Err(RecvTimeoutError::Timeout) => {
                return Err("the server did not answer in time".to_owned());
            }
            Err(RecvTimeoutError::Disconnected) => return Err("the server ended".to_owned()),
        };
        let found = serde_json::from_str::<Value>(&line)
            .ok()
            .and_then(|m| response_for(&m, id));
        if let Some(answer) = found {
            return answer;
        }
    }
}

/// Send a request and wait for its answer.
pub fn stdio_request(link: &mut StdioLink, method: &str, params: &Value) -> Result<Value, String> {
    let id = link.next_id;
    link.next_id += 1;
    send_line(link, &client_request(id, method, params))?;
    wait_for(link, id)
}

/// Stop the program.
pub fn stdio_close(mut link: StdioLink) {
    let _ = link.child.kill();
    let _ = link.child.wait();
}
