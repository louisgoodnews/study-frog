//! A socket of a script's own for one run (ADR 0013): served with the script's access in place of the
//! instance's policy, or, from `studyfrog script run` outside the instance, a proxy to the instance's
//! socket that refuses what the access does not allow. On Unix it is a socket file; on Windows a loopback
//! port whose clients send the run's token first (ADR 0017). Removed again when the run ends.

#[cfg(unix)]
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::control_cmd::{ControlPolicy, allowed};
use crate::control_conn::ConnCtx;
use crate::control_logs::{SharedOut, write_line};
use crate::control_parse::parse_request;
use crate::control_reply::err_line;
use crate::control_socket::{Endpoint, Listener, Stream, bind_loopback, connect_stream, serve_client};
use crate::control_token::token_matches;

/// A socket that lives for one run.
pub struct RunSocket {
    /// Where the script connects, with the token it sends first (`None` on Unix).
    pub endpoint: Endpoint,
    /// Set when the run ended, so the accepting thread stops.
    pub stop: Arc<AtomicBool>,
}

/// A fresh socket path in `run`: `script-<pid>-<n>.sock`.
pub fn run_socket_path(run: &Path) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    run.join(format!("script-{}-{n}.sock", std::process::id()))
}

/// Bind a run's listener: a private socket file on Unix, a loopback port with a token elsewhere.
#[cfg(unix)]
fn bind_scoped(path: &Path) -> io::Result<(Listener, Endpoint)> {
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
fn bind_scoped(_path: &Path) -> io::Result<(Listener, Endpoint)> {
    bind_loopback()
}

fn accept_until_stopped(
    listener: Listener,
    stop: Arc<AtomicBool>,
    each: impl Fn(Stream) + Send + 'static,
) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            each(stream);
        }
    });
}

/// Serve a socket in `run` whose requests run under `policy` (in this instance).
pub fn serve_scoped(run: &Path, ctx: &ConnCtx, policy: ControlPolicy) -> io::Result<RunSocket> {
    let (listener, endpoint) = bind_scoped(&run_socket_path(run))?;
    let stop = Arc::new(AtomicBool::new(false));
    let ctx = ConnCtx {
        scope: Some(policy),
        ..ctx.clone()
    };
    let token = endpoint.token.clone();
    accept_until_stopped(listener, stop.clone(), move |stream| {
        let ctx = ctx.clone();
        let token = token.clone();
        std::thread::spawn(move || serve_client(&ctx, stream, token.as_deref()));
    });
    Ok(RunSocket { endpoint, stop })
}

/// Copy one client to `upstream`, answering requests `policy` refuses itself. A client of a token socket
/// sends the token first, and is closed unanswered when it is wrong.
fn proxy_client(
    client: Stream,
    upstream: &Endpoint,
    policy: ControlPolicy,
    token: Option<&str>,
) -> io::Result<()> {
    let mut reader = BufReader::new(client.try_clone()?);
    if let Some(expected) = token {
        let mut first = String::new();
        reader.read_line(&mut first)?;
        if !token_matches(first.trim_end(), expected) {
            return Ok(());
        }
    }
    let up = connect_stream(upstream)?;
    let out: SharedOut = Arc::new(Mutex::new(Box::new(client)));
    let (back, up_reader) = (out.clone(), up.try_clone()?);
    std::thread::spawn(move || {
        for line in BufReader::new(up_reader).lines().map_while(Result::ok) {
            if write_line(&back, &line).is_err() {
                return;
            }
        }
    });
    let up_out: SharedOut = Arc::new(Mutex::new(Box::new(up)));
    for line in reader.lines().map_while(Result::ok) {
        let refused = match parse_request(&line) {
            Ok(req) => allowed(&policy, &req.cmd)
                .err()
                .map(|why| err_line(&req.id, &why)),
            Err(_) => None,
        };
        match refused {
            Some(answer) => write_line(&out, &answer)?,
            None => write_line(&up_out, &line)?,
        }
    }
    Ok(())
}

/// Serve a socket in `run` that forwards to `upstream` what `policy` allows.
pub fn serve_proxy(run: &Path, upstream: Endpoint, policy: ControlPolicy) -> io::Result<RunSocket> {
    let (listener, endpoint) = bind_scoped(&run_socket_path(run))?;
    let stop = Arc::new(AtomicBool::new(false));
    let token = endpoint.token.clone();
    accept_until_stopped(listener, stop.clone(), move |stream| {
        let up = upstream.clone();
        let token = token.clone();
        std::thread::spawn(move || proxy_client(stream, &up, policy, token.as_deref()));
    });
    Ok(RunSocket { endpoint, stop })
}

/// End the socket: stop accepting, wake the accepting thread, and remove the socket file on Unix.
pub fn close_run_socket(s: &RunSocket) {
    s.stop.store(true, Ordering::Relaxed);
    let _ = connect_stream(&s.endpoint);
    #[cfg(unix)]
    let _ = fs::remove_file(&s.endpoint.address);
}
