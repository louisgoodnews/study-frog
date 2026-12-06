//! The metadata file `run/control.json`: written when the listener is up, read by `studyfrog ctl`, removed on exit.

use std::fs;
use std::io;
use std::path::Path;

#[cfg(unix)]
use super::bind::socket_path;
use super::{ControlGuard, Endpoint, META_FILE};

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
