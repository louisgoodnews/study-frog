//! Running the control protocol headless: commands in, replies out, with the same `apply` and
//! `execute` the window uses. No window is opened.

use std::collections::VecDeque;
use std::io::{self, BufRead, Write};

use serde_json::{Value, json};
use studyfrog_config::home::log_files;
use studyfrog_service::logs::tail;

use crate::control::{Command, logs_json, parse, state_json};
use crate::effect::Effect;
use crate::exec::{Worker, execute};
use crate::host::{Host, extensions_of};
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::runtime::{headless_worker, home_layout_from_env};
use crate::state::Extensions;
use crate::state::Screen;

/// Effects and messages a single command may cause before the loop gives up.
const MAX_STEPS: usize = 10_000;

fn now_ns() -> i64 {
    crate::app_log::now_ms().0.saturating_mul(1_000_000)
}

/// Perform the effects, and the effects their results cause, until nothing is left to do.
pub fn settle(model: &mut Model, worker: &mut Worker, effects: Vec<Effect>) {
    let mut queue: VecDeque<Effect> = effects.into();
    let mut steps = 0;
    while let Some(effect) = queue.pop_front() {
        steps += 1;
        if steps > MAX_STEPS {
            break;
        }
        for msg in execute(worker, effect, now_ns()) {
            queue.extend(apply(model, msg));
        }
    }
}

/// Carry out one command and say what it replied. Returns `false` when the session should end.
pub fn handle(model: &mut Model, worker: &mut Worker, cmd: Command) -> (Value, bool) {
    match cmd {
        Command::Quit => (json!({"ok": true}), false),
        Command::State => (json!({"ok": true, "state": state_json(&model.state)}), true),
        Command::Nav(screen) => {
            navigate(model, worker, screen);
            (json!({"ok": true, "state": state_json(&model.state)}), true)
        }
        Command::Open(path) => {
            let effects = apply(model, Msg::Navigate(Screen::Home));
            settle(model, worker, effects);
            let effects = vec![Effect::OpenVault(path)];
            settle(model, worker, effects);
            (json!({"ok": true, "state": state_json(&model.state)}), true)
        }
        Command::Logs(n) => (json!({"ok": true, "logs": read_logs(n)}), true),
    }
}

fn navigate(model: &mut Model, worker: &mut Worker, screen: Screen) {
    let effects = apply(model, Msg::Navigate(screen));
    settle(model, worker, effects);
}

fn read_logs(n: usize) -> Value {
    let Some(layout) = home_layout_from_env() else {
        return json!([]);
    };
    match tail(&log_files(&layout).jsonl, n) {
        Ok(lines) => logs_json(&lines),
        Err(_) => json!([]),
    }
}

/// Run the protocol on this process's standard streams, with the folders and models of the window.
pub fn run_headless(input: impl BufRead, out: impl Write, host: Host) -> io::Result<()> {
    let extensions = extensions_of(&host.registry);
    run_stdio(input, out, headless_worker(host), extensions)
}

/// Read commands from `input` and write one reply line per command to `out`, until `quit` or the end of input.
pub fn run_stdio(
    input: impl BufRead,
    mut out: impl Write,
    mut worker: Worker,
    extensions: Extensions,
) -> io::Result<()> {
    let mut model = Model::default();
    model.state.extensions = extensions;
    settle(&mut model, &mut worker, vec![Effect::LoadAppSettings]);
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let (reply, keep_going) = match parse(&line) {
            Ok(cmd) => handle(&mut model, &mut worker, cmd),
            Err(e) => (json!({"ok": false, "error": e}), true),
        };
        writeln!(out, "{reply}")?;
        out.flush()?;
        if !keep_going {
            break;
        }
    }
    Ok(())
}
