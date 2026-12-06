//! `studyfrog ctl [--socket PATH] <command> [args...]`: send one control request to a running
//! instance and print its answer (and, for `logs --follow`, every log event after it) as JSON lines.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;

use serde_json::Value;

use crate::control_socket::{Endpoint, endpoint_from_meta};

/// The socket to use and the words of the command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtlArgs {
    /// `--socket PATH`, else `<app home>/run/control.sock`.
    pub socket: Option<PathBuf>,
    /// The command and its arguments.
    pub words: Vec<String>,
}

/// Read the arguments after `ctl`.
pub fn parse_ctl_args(args: &[String]) -> Result<CtlArgs, String> {
    let (socket, words) = match args {
        [flag, path, rest @ ..] if flag == "--socket" => (Some(PathBuf::from(path)), rest),
        [flag] if flag == "--socket" => return Err("--socket needs a path".into()),
        rest => (None, rest),
    };
    if words.is_empty() {
        return Err(
            "give a command, such as `studyfrog ctl state` (`studyfrog ctl help` lists them)"
                .into(),
        );
    }
    Ok(CtlArgs {
        socket,
        words: words.to_vec(),
    })
}

/// The request line for the words: the first word is the command, the rest its arguments, so no
/// quoting is lost on the way.
pub fn request_line(words: &[String]) -> String {
    let (cmd, args) = words
        .split_first()
        .map_or(("", &[][..]), |(c, a)| (c.as_str(), a));
    serde_json::json!({"id": 1, "cmd": cmd, "args": args}).to_string()
}

/// Whether a printed line ends the exchange: an answer that does not start a follow.
fn ends(line: &str) -> Option<bool> {
    let v: Value = serde_json::from_str(line).ok()?;
    let ok = v.get("ok")?.as_bool()?;
    let following = v.pointer("/result/following").and_then(Value::as_bool) == Some(true);
    Some(!(ok && following))
}

/// Send `line` to the endpoint and copy the answer (and events that follow it) to `out`; whether the answer
/// was a success. An endpoint with a token sends the token as its first line (ADR 0017).
pub fn exchange(endpoint: &Endpoint, line: &str, out: &mut impl Write) -> io::Result<bool> {
    match &endpoint.token {
        Some(token) => {
            let mut stream =
                TcpStream::connect(&endpoint.address).map_err(|e| connect_error(endpoint, &e))?;
            writeln!(stream, "{token}")?;
            answer_on(&mut stream, line, out)
        }
        None => unix_exchange(endpoint, line, out),
    }
}

/// The exchange over the Unix socket file (the endpoint has no token).
#[cfg(unix)]
fn unix_exchange(endpoint: &Endpoint, line: &str, out: &mut impl Write) -> io::Result<bool> {
    let mut stream = std::os::unix::net::UnixStream::connect(&endpoint.address)
        .map_err(|e| connect_error(endpoint, &e))?;
    answer_on(&mut stream, line, out)
}

/// Off Unix there is no socket file: an endpoint without a token cannot be reached.
#[cfg(not(unix))]
fn unix_exchange(_: &Endpoint, _: &str, _: &mut impl Write) -> io::Result<bool> {
    Err(io::Error::other(
        "this instance has no token, so it cannot be reached on this system",
    ))
}

/// The error for a failed connection, naming the endpoint and suggesting that StudyFrog may not be running.
fn connect_error(endpoint: &Endpoint, e: &io::Error) -> io::Error {
    io::Error::new(
        e.kind(),
        format!("{}: {e} (is StudyFrog running?)", endpoint.address),
    )
}

/// Write the request on an open connection and copy every answer line until one ends the exchange.
fn answer_on<S: Read + Write>(
    stream: &mut S,
    line: &str,
    out: &mut impl Write,
) -> io::Result<bool> {
    writeln!(stream, "{line}")?;
    let mut ok = false;
    for got in BufReader::new(&mut *stream).lines() {
        let got = got?;
        writeln!(out, "{got}")?;
        out.flush()?;
        if let Some(done) = ends(&got) {
            ok = got.contains("\"ok\":true");
            if done {
                break;
            }
        }
    }
    Ok(ok)
}

/// Run `ctl`; the exit code (0 when the answer was a success). Without `--socket`, the endpoint is the one the
/// running instance published in `run/control.json`.
pub fn run(args: &[String]) -> u8 {
    let result = parse_ctl_args(args).and_then(|a| {
        let run = crate::runtime::paths()
            .map(|p| p.run)
            .ok_or("no application home is known")?;
        let endpoint = match a.socket {
            Some(path) => Endpoint {
                address: path.display().to_string(),
                token: None,
            },
            None => endpoint_from_meta(&run).map_err(|e| format!("{e} (is StudyFrog running?)"))?,
        };
        exchange(&endpoint, &request_line(&a.words), &mut io::stdout().lock())
            .map_err(|e| e.to_string())
    });
    match result {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("studyfrog ctl: {e}");
            2
        }
    }
}
