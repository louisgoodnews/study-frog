//! Connecting to the control listener, and serving the clients that connect to it.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use crate::control_conn::{ConnCtx, serve_connection};
use crate::control_logs::SharedOut;
use crate::control_token::token_matches;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

use super::{Endpoint, Stream};

/// One accepted connection of either kind. A duplicate shares the connection, so one handle can read while the other writes.
pub trait ClientStream: Read + Write + Send + Sized + 'static {
    /// A second handle to the same connection.
    fn duplicate(&self) -> io::Result<Self>;
}

impl ClientStream for TcpStream {
    fn duplicate(&self) -> io::Result<Self> {
        self.try_clone()
    }
}

#[cfg(unix)]
impl ClientStream for UnixStream {
    fn duplicate(&self) -> io::Result<Self> {
        self.try_clone()
    }
}

/// A listener that accepts clients: a Unix socket, or a loopback port on any platform.
pub trait ListenSocket: Send + 'static {
    /// The kind of connection it accepts.
    type Client: ClientStream;
    /// Wait for the next client.
    fn accept_client(&self) -> io::Result<Self::Client>;
}

impl ListenSocket for TcpListener {
    type Client = TcpStream;
    fn accept_client(&self) -> io::Result<TcpStream> {
        self.accept().map(|(s, _)| s)
    }
}

#[cfg(unix)]
impl ListenSocket for UnixListener {
    type Client = UnixStream;
    fn accept_client(&self) -> io::Result<UnixStream> {
        self.accept().map(|(s, _)| s)
    }
}

/// Open a connection to an endpoint: the socket path on Unix; on Windows `host:port`, sending the token first.
#[cfg(unix)]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    UnixStream::connect(&endpoint.address)
}

/// Open a connection to an endpoint: `host:port`, sending the token first when there is one.
#[cfg(not(unix))]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    let mut stream = TcpStream::connect(&endpoint.address)?;
    if let Some(token) = &endpoint.token {
        writeln!(stream, "{token}")?;
    }
    Ok(stream)
}

/// Serve one client. With a token, the first line must be the token or the connection is closed unanswered.
pub fn serve_client<S: ClientStream>(ctx: &ConnCtx, stream: S, token: Option<&str>) {
    let Ok(reader) = stream.duplicate() else {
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
pub fn serve<L: ListenSocket>(listener: L, ctx: ConnCtx, token: Option<String>) {
    std::thread::spawn(move || {
        loop {
            if let Ok(stream) = listener.accept_client() {
                let ctx = ctx.clone();
                let token = token.clone();
                std::thread::spawn(move || serve_client(&ctx, stream, token.as_deref()));
            }
        }
    });
}
