//! The control listener of a running instance (ADR 0017). On Unix it is `<app home>/run/control.sock`, which only
//! the user may open. On Windows it is a loopback TCP port on `127.0.0.1`, and a connection must send a random token
//! as its first line. `run/control.json` names the endpoint and the process that serves it. A listener left by an
//! instance that is gone is replaced; one that answers belongs to another instance and is left alone.

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::control_conn::{ConnCtx, serve_connection};
use crate::control_logs::SharedOut;
use crate::control_token::{ephemeral_token, token_matches};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

/// The Unix socket's file name inside `run/`.
#[cfg(unix)]
pub const SOCKET_FILE: &str = "control.sock";
/// The file naming the serving process, inside `run/`.
pub const META_FILE: &str = "control.json";

/// The listener of this platform.
#[cfg(unix)]
pub type Listener = UnixListener;
/// One accepted client of this platform.
#[cfg(unix)]
pub type Stream = UnixStream;
/// The listener of this platform.
#[cfg(not(unix))]
pub type Listener = TcpListener;
/// One accepted client of this platform.
#[cfg(not(unix))]
pub type Stream = TcpStream;

/// Where a client connects: a socket path (Unix) or `host:port` with the token the client must send first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// The socket path, or `host:port`.
    pub address: String,
    /// The token a client sends first; `None` when the socket's file mode is the only guard.
    pub token: Option<String>,
}

/// The listener files and the metadata file; removed again when this is dropped.
pub struct ControlGuard {
    /// The socket file (Unix only; on Windows this is the metadata file again).
    pub socket: PathBuf,
    /// The metadata.
    pub meta: PathBuf,
}

impl Drop for ControlGuard {
    fn drop(&mut self) {
        release(self);
    }
}

/// Remove the socket and the metadata, if they are still ours.
pub fn release(g: &ControlGuard) {
    let ours = fs::read_to_string(&g.meta)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("pid").and_then(serde_json::Value::as_u64))
        == Some(u64::from(std::process::id()));
    if ours {
        #[cfg(unix)]
        let _ = fs::remove_file(&g.socket);
        let _ = fs::remove_file(&g.meta);
    }
}

/// The socket path inside a `run/` directory.
#[cfg(unix)]
pub fn socket_path(run: &Path) -> PathBuf {
    run.join(SOCKET_FILE)
}

/// Bind the control listener in `run`. On Unix this creates the directory (only the user may enter it) and fails
/// when another instance answers on the socket. On Windows it binds a loopback port.
#[cfg(unix)]
pub fn bind(run: &Path) -> io::Result<(Listener, Endpoint)> {
    fs::create_dir_all(run)?;
    fs::set_permissions(run, fs::Permissions::from_mode(0o700))?;
    let path = socket_path(run);
    if path.exists() {
        if UnixStream::connect(&path).is_ok() {
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                format!("another StudyFrog instance is serving {}", path.display()),
            ));
        }
        fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    let endpoint = Endpoint {
        address: path.display().to_string(),
        token: None,
    };
    Ok((listener, endpoint))
}

/// Bind the control listener in `run` (on Windows, a loopback port and a token).
#[cfg(not(unix))]
pub fn bind(run: &Path) -> io::Result<(Listener, Endpoint)> {
    fs::create_dir_all(run)?;
    bind_loopback()
}

/// Bind a loopback TCP listener on an ephemeral port with a new token. Compiled on every platform so the token
/// protocol is tested everywhere; Windows uses it as the control listener.
pub fn bind_loopback() -> io::Result<(TcpListener, Endpoint)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?.to_string();
    let token = ephemeral_token()?;
    Ok((
        listener,
        Endpoint {
            address,
            token: Some(token),
        },
    ))
}

/// Write `run/control.json` for the endpoint and return the guard that removes it again.
pub fn publish(
    run: &Path,
    mode: &str,
    vault: Option<&str>,
    now_ms: i64,
    endpoint: &Endpoint,
) -> io::Result<ControlGuard> {
    let meta = run.join(META_FILE);
    let text = serde_json::json!({
        "pid": std::process::id(), "socket": endpoint.address, "token": endpoint.token,
        "mode": mode, "vault": vault, "started_ms": now_ms,
        "version": env!("CARGO_PKG_VERSION"), "protocol": 1,
    });
    fs::write(&meta, format!("{text}\n"))?;
    #[cfg(unix)]
    let socket = socket_path(run);
    #[cfg(not(unix))]
    let socket = run.join(META_FILE);
    Ok(ControlGuard { socket, meta })
}

/// Open a connection to an endpoint: the socket path on Unix; on Windows `host:port`, sending the token first.
#[cfg(unix)]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    UnixStream::connect(&endpoint.address)
}

/// Open a connection to an endpoint: `host:port`, sending the token first when there is one.
#[cfg(not(unix))]
pub fn connect_stream(endpoint: &Endpoint) -> io::Result<Stream> {
    use std::io::Write;
    let mut stream = TcpStream::connect(&endpoint.address)?;
    if let Some(token) = &endpoint.token {
        writeln!(stream, "{token}")?;
    }
    Ok(stream)
}

/// Read the endpoint a running instance published in `run/control.json`.
pub fn endpoint_from_meta(run: &Path) -> io::Result<Endpoint> {
    let text = fs::read_to_string(run.join(META_FILE))?;
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let address = v
        .get("socket")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no socket in control.json"))?;
    let token = v
        .get("token")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    Ok(Endpoint {
        address: address.to_owned(),
        token,
    })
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

