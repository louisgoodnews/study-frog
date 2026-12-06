//! Connecting to the control listener, and serving the clients that connect to it.

use std::io::{self, BufRead, BufReader};
use std::sync::{Arc, Mutex};

use crate::control_conn::{ConnCtx, serve_connection};
use crate::control_logs::SharedOut;
use crate::control_token::token_matches;

#[cfg(unix)]
use std::os::unix::net::UnixStream;

use super::{Endpoint, Listener, Stream};

/// Open a connection to an endpoint: the socket path on Unix; on Windows `host:port`, sending the token first.
#[cfg(unix)]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    UnixStream::connect(&endpoint.address)
}

/// Open a connection to an endpoint: `host:port`, sending the token first when there is one.
#[cfg(not(unix))]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    use std::io::Write;
    use std::net::TcpStream;
    let mut stream = TcpStream::connect(&endpoint.address)?;
    if let Some(token) = &endpoint.token {
        writeln!(stream, "{token}")?;
    }
    Ok(stream)
}

/// Serve one client. With a token, the first line must be the token or the connection is closed unanswered.
pub fn serve_client(ctx: &ConnCtx, stream: Stream, token: Option<&str>) {
    let Ok(reader) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader);
    if let Some(expected) = token {
        let mut first = String::new();
        let sent = reader.read_line(&mut first).is_ok();
        if !sent || !token_matches(first.trim_end(), expected) {
            return;
        }
    }
    let out: SharedOut = Arc::new(Mutex::new(Box::new(stream)));
    serve_connection(ctx, reader, &out);
}

/// Accept clients on a thread of their own, each served on its own thread.
pub fn serve(listener: Listener, ctx: ConnCtx, token: Option<String>) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let ctx = ctx.clone();
            let token = token.clone();
            std::thread::spawn(move || serve_client(&ctx, stream, token.as_deref()));
        }
    });
}
