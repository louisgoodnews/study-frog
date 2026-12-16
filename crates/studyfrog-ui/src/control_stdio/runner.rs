//! Starts the scripts runner of the headless run, which runs the jobs of `scripts/scripts.toml`.

use std::sync::Arc;

use crate::control_conn::ConnCtx;
use crate::runtime::paths;

/// Run the jobs of `scripts/scripts.toml` in this instance.
pub fn start_scripts(ctx: &ConnCtx) -> Option<crate::script_runner::Runner> {
    use crate::script_runner::{Runner, child_pause, start_runner};
    let (Some(paths), Some(bus)) = (paths(), ctx.events.clone()) else {
        return None;
    };
    let runner = Runner {
        paths,
        ctx: ctx.clone(),
        bus,
        running: Arc::default(),
        pause: child_pause,
    };
    start_runner(&runner, crate::cli::pause);
    Some(runner)
}
