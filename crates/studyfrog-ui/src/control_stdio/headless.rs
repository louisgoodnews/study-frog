//! The headless run: serves control requests read from standard input and the socket, until the input
//! ends or, in daemon mode, until the process is stopped.

use std::io::{self, BufReader};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use crate::control_conn::{ConnCtx, Job, serve_connection};
use crate::control_engine::engine_loop;
use crate::control_logs::SharedOut;
use crate::host::Host;

use super::args::parse_control_args;
use super::clock::system_clock;
use super::engine::engine_new;
use super::socket::serve_socket;

/// Run the headless instance until standard input ends; the exit code.
pub fn run(args: &[String], host: Host, log: Option<studyfrog_logging::LogHandle>) -> u8 {
    let a = match parse_control_args(args.get(1..).unwrap_or_default()) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("studyfrog --control-stdio: {e}");
            return 2;
        }
    };
    let bus = crate::control_events::bus_new();
    let clock = system_clock();
    let mut engine = engine_new(host, a.policy, clock, a.vault.clone(), Some(bus.clone()));
    if let Some(n) = engine.model.state.notice.as_ref() {
        eprintln!("studyfrog --control-stdio: {}", n.text);
    }
    let (inbox, jobs) = channel();
    let ctx = ConnCtx {
        inbox,
        wake: Arc::new(|| {}),
        logs: engine.logs.clone(),
        wait: crate::cli::pause,
        events: Some(bus),
        scope: None,
        log,
    };
    let vault = engine.model.state.vault.as_ref().map(|v| v.root.clone());
    let _guard = if a.no_socket {
        None
    } else {
        serve_socket(&ctx, vault.as_deref())
    };
    #[cfg(unix)]
    if !a.no_scripts {
        let _ = super::runner::start_scripts(&ctx);
    }
    if a.daemon {
        crate::control_stop::serve_until_signal(ctx.inbox.clone());
        engine_loop(&mut engine, &jobs);
        return 0;
    }
    let stdin_ctx = ctx.clone();
    std::thread::spawn(move || {
        let out: SharedOut = Arc::new(Mutex::new(Box::new(io::stdout())));
        serve_connection(&stdin_ctx, BufReader::new(io::stdin()), &out);
        let _ = stdin_ctx.inbox.send(Job::Quit);
    });
    drop(ctx);
    engine_loop(&mut engine, &jobs);
    0
}
