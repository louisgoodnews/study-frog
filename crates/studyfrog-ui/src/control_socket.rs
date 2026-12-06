//! The control listener of a running instance (ADR 0017). On Unix it is `<app home>/run/control.sock`, which only
//! the user may open. On Windows it is a loopback TCP port on `127.0.0.1`, and a connection must send a random token
//! as its first line. `run/control.json` names the endpoint and the process that serves it. A listener left by an
//! instance that is gone is replaced; one that answers belongs to another instance and is left alone.

mod bind;
mod meta;
mod serve;

#[cfg(not(unix))]
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

#[cfg(unix)]
pub use bind::socket_path;
pub use bind::{bind, bind_loopback};
pub use meta::{endpoint_from_meta, publish, release};
pub use serve::{connect_stream, serve, serve_client};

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
