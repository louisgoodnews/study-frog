//! The socket a run's requests go through: a socket of its own in this instance, or a proxy to another instance.

use std::io;

use studyfrog_config::paths::AppPaths;
use studyfrog_service::scripting::config::Access;

use crate::control_socket::Endpoint;
use crate::script_socket::{RunSocket, serve_proxy, serve_scoped};

use super::{Route, access_policy};

/// Serve the run's socket for `route`; `None` for a route whose socket already exists (`Route::Direct`).
pub(super) fn socket_for(
    paths: &AppPaths,
    route: &Route,
    a: Access,
) -> io::Result<Option<RunSocket>> {
    Ok(Some(match route {
        Route::Instance(ctx) => serve_scoped(&paths.run, ctx, access_policy(a))?,
        Route::Proxy(up) => {
            let upstream = Endpoint {
                address: up.display().to_string(),
                token: None,
            };
            serve_proxy(&paths.run, upstream, access_policy(a))?
        }
        Route::Direct(_) => return Ok(None),
    }))
}
