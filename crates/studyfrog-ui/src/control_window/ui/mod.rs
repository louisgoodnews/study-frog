//! `ui tree`, `ui find LABEL` and `ui click LABEL` in the window. The protocol asks egui for the
//! frame's widget tree and answers from it. A click is queued; it is answered after the frame that
//! took it has been drawn and the worker is idle.
//!
//! The steps that answer a pending command are in `steps`.

mod steps;

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Instant;

use eframe::egui;
use serde_json::Value;

use crate::control_cmd::ui::UiCmd;
use crate::control_cmd::{ControlPolicy, Request};
use crate::control_window::PHASE_WAIT;
use crate::control_window::tree::{self, Shared};

/// A widget command waiting for its frame.
pub struct UiPending {
    /// The request.
    pub req: Request,
    /// Where the answer goes.
    pub reply: Sender<String>,
    /// What it asks for.
    pub cmd: UiCmd,
    /// What requests may change (a click on a destructive label needs the flag).
    pub policy: ControlPolicy,
    /// Answer only from a tree copied after this count.
    pub after: u64,
    /// When the command started waiting for its frame.
    pub since: Instant,
    /// The answer, once the click or scroll was queued (it is sent after the frames that take it).
    pub acted: Option<Value>,
}

/// What the next step of a widget command is.
enum Next {
    /// Keep waiting (a click was queued).
    Wait,
    /// The answer.
    Done(Result<Value, String>),
}

/// Labels that delete or discard: a click on them needs `--control-allow-destructive`.
pub fn destructive(label: &str) -> bool {
    let l = label.to_lowercase();
    ["delete", "remove", "discard", "erase"]
        .iter()
        .any(|w| l.contains(w))
}

/// Start a widget command: the window draws a frame with its tree from now on.
pub fn start(
    tree: &Shared,
    ctx: &egui::Context,
    req: Request,
    reply: Sender<String>,
    cmd: UiCmd,
    policy: ControlPolicy,
) -> UiPending {
    let after = tree::want(tree, true);
    ctx.enable_accesskit();
    UiPending {
        req,
        reply,
        cmd,
        policy,
        after,
        since: Instant::now(),
        acted: None,
    }
}

/// One frame of a widget command. Returns the command again while it still waits; otherwise it is
/// answered here.
pub fn pump(
    tree: &Shared,
    ctx: &egui::Context,
    idle: bool,
    mut p: UiPending,
    logs: Option<&PathBuf>,
    wall_ms: i64,
) -> Option<UiPending> {
    ctx.request_repaint();
    let now = tree::captures(tree);
    let ready = (now > p.after && idle) || p.since.elapsed() >= PHASE_WAIT;
    if !ready {
        return Some(p);
    }
    match steps::advance(tree, ctx, &mut p, now) {
        Next::Wait => Some(p),
        Next::Done(result) => {
            steps::finish(tree, ctx, p, result, logs, wall_ms);
            None
        }
    }
}
