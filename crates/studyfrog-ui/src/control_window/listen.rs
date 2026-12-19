//! Opens the window's control listener: binds the socket, publishes it, and serves the requests on it.

use eframe::egui;

use crate::control_cmd::ControlPolicy;

use super::{WindowControl, tree};

/// Serve the control listener for this window; `None` (with the reason on standard error) when there
/// is no application home or another instance serves it.
pub fn window_control_new(
    ctx: &egui::Context,
    policy: ControlPolicy,
    events: crate::control_events::EventBus,
    log: Option<studyfrog_logging::LogHandle>,
) -> Option<WindowControl> {
    use crate::control_conn::ConnCtx;
    use crate::control_socket::{bind, publish, serve};
    let p = crate::runtime::paths()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0));
    let bound = bind(&p.run)
        .and_then(|(l, ep)| Ok((l, ep.clone(), publish(&p.run, "window", None, now, &ep)?)));
    let (listener, endpoint, guard) = match bound {
        Ok(b) => b,
        Err(e) => {
            eprintln!("studyfrog: the control socket is not served: {e}");
            return None;
        }
    };
    let tree = tree::slot_new();
    ctx.add_plugin(tree::TreePlugin { slot: tree.clone() });
    let (inbox, jobs) = std::sync::mpsc::channel();
    let repaint = ctx.clone();
    let wake: crate::control_conn::Wake = std::sync::Arc::new(move || repaint.request_repaint());
    let logs = Some(p.logs.clone());
    let ctx = ConnCtx {
        inbox,
        wake,
        logs: logs.clone(),
        wait: crate::cli::pause,
        events: Some(events),
        scope: None,
        log,
    };
    serve(listener, ctx.clone(), endpoint.token.clone());
    Some(WindowControl {
        jobs,
        pending: None,
        policy,
        logs,
        ctx: Some(ctx),
        guard: Some(guard),
        tree: Some(tree),
        ui: None,
        shots: Vec::new(),
    })
}
