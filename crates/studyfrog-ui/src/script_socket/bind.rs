//! Binding a run's own listener: a private socket file on Unix, a loopback port with its own token elsewhere.

use std::io;
use std::path::Path;

#[cfg(unix)]
use std::fs;

#[cfg(not(unix))]
use crate::control_socket::bind_loopback;
use crate::control_socket::{Endpoint, Listener};

/// Bind a run's listener: a private socket file on Unix, a loopback port with a token elsewhere.
#[cfg(unix)]
pub fn bind_scoped(path: &Path) -> io::Result<(Listener, Endpoint)> {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    let _ = fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    let endpoint = Endpoint {
        address: path.display().to_string(),
        token: None,
    };
    Ok((listener, endpoint))
}

/// Bind a run's listener on a loopback port with its own token (ADR 0017).
#[cfg(not(unix))]
pub fn bind_scoped(_path: &Path) -> io::Result<(Listener, Endpoint)> {
    bind_loopback()
}
