//! Binding the control listener: the Unix socket file, or a loopback port with a token on any platform.

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

use crate::control_token::ephemeral_token;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

#[cfg(not(unix))]
use super::{Endpoint, Listener};
#[cfg(unix)]
use super::{Endpoint, Listener, SOCKET_FILE};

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
