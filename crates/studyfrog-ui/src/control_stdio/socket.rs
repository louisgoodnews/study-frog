//! Binds, publishes and serves the control socket of the headless run; says why when it cannot.

use std::path::PathBuf;

use crate::control_conn::ConnCtx;
use crate::runtime::paths;

use super::clock::wall_ms;

/// Bind the control socket under the run folder, publish it for `vault`, and serve it. `None` when it
/// cannot be bound (the reason is printed to standard error).
pub(super) fn serve_socket(
    ctx: &ConnCtx,
    vault: Option<&str>,
) -> Option<crate::control_socket::ControlGuard> {
    use crate::control_socket::{bind, publish, serve};
    let run: PathBuf = paths()?.run;
    let bound = bind(&run).and_then(|(l, ep)| {
        Ok((
            l,
            ep.clone(),
            publish(&run, "headless", vault, wall_ms(), &ep)?,
        ))
    });
    match bound {
        Ok((listener, endpoint, guard)) => {
            serve(listener, ctx.clone(), endpoint.token.clone());
            Some(guard)
        }
        Err(e) => {
            eprintln!("studyfrog --control-stdio: no control socket: {e}");
            None
        }
    }
}
