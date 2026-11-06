//! The worker thread: runs effects off the UI thread and sends the results back as messages.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use studyfrog_config::home::{HomeLayout, home_layout, studyfrog_root};
use studyfrog_service::home_migrate::copy_missing;
use studyfrog_slm::models::models_dir;
use studyfrog_store::app_config::app_config_dir;

use crate::effect::Effect;
use crate::exec::{execute, worker_with_host};
use crate::host::Host;
use crate::msg::Msg;

/// Channels to and from the worker.
pub struct Runtime {
    /// Effects to perform.
    pub effects: Sender<Effect>,
    /// Results to apply.
    pub msgs: Receiver<Msg>,
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}

/// The old configuration folder (`$XDG_CONFIG_HOME/studyfrog`), read once to move its files.
pub(crate) fn legacy_config_dir() -> Option<std::path::PathBuf> {
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let home = std::env::var("HOME").ok();
    app_config_dir(xdg.as_deref(), home.as_deref())
}

/// The application folders from the environment: `STUDYFROG_HOME`, else `~/.local/share/studyfrog`.
/// `None` when no home directory is known.
pub(crate) fn home_layout_from_env() -> Option<HomeLayout> {
    let var = |k: &str| std::env::var(k).ok();
    let root = studyfrog_root(
        var("STUDYFROG_HOME").as_deref(),
        var("XDG_DATA_HOME").as_deref(),
        var("HOME").as_deref(),
    )?;
    Some(home_layout(&root))
}

/// The settings folder in use. Settings from the old folder are copied in, where missing.
pub(crate) fn settings_dir() -> Option<std::path::PathBuf> {
    let Some(layout) = home_layout_from_env() else {
        return legacy_config_dir();
    };
    if let Some(legacy) = legacy_config_dir() {
        let _ = copy_missing(&legacy, &layout.config);
    }
    Some(layout.config)
}

/// `$XDG_STATE_HOME/studyfrog`, else `$HOME/.local/state/studyfrog`: where the agent logs its calls.
fn state_dir() -> Option<std::path::PathBuf> {
    let non_empty = |v: Option<String>| v.filter(|s| !s.is_empty()).map(std::path::PathBuf::from);
    let base = non_empty(std::env::var("XDG_STATE_HOME").ok()).or_else(|| {
        non_empty(std::env::var("HOME").ok()).map(|h| h.join(".local").join("state"))
    })?;
    Some(base.join("studyfrog"))
}

/// A worker for a run without a window: the same folders and models as the window uses.
pub fn headless_worker(host: Host) -> crate::exec::Worker {
    let models = {
        let xdg = std::env::var("XDG_DATA_HOME").ok();
        let home = std::env::var("HOME").ok();
        models_dir(xdg.as_deref(), home.as_deref())
    };
    crate::exec::worker_with_host(settings_dir(), models, host)
}

/// Start the worker. It repaints the window whenever it has produced messages.
pub fn spawn(ctx: egui::Context, host: Host) -> Runtime {
    let (effects, effect_rx) = channel::<Effect>();
    let (msg_tx, msgs) = channel::<Msg>();
    thread::spawn(move || {
        let models = {
            let xdg = std::env::var("XDG_DATA_HOME").ok();
            let home = std::env::var("HOME").ok();
            models_dir(xdg.as_deref(), home.as_deref())
        };
        let mut worker = worker_with_host(settings_dir(), models, host);
        worker.state_dir = state_dir();
        while let Ok(effect) = effect_rx.recv() {
            for msg in execute(&mut worker, effect, now_ns()) {
                if msg_tx.send(msg).is_err() {
                    return;
                }
            }
            ctx.request_repaint();
        }
    });
    Runtime { effects, msgs }
}
