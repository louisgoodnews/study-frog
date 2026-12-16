//! The control protocol inside the running window: requests from `run/control.sock` are taken one
//! at a time, each phase of a command is applied in a frame, and the answer is sent once the worker
//! has nothing left to do. `screenshot` asks the window for a picture.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

use eframe::egui;

use crate::control_cmd::{ControlPolicy, Request};
use crate::control_conn::Job;
pub mod tree;
pub mod ui;
mod begin;
mod listen;
pub use listen::window_control_new;
use begin::start;
use crate::control_engine::log_failure;
use crate::control_reply::{err_line, ok_line, result_for};
use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::state::Notice;

/// Frames a command may wait for the worker before it is answered with what is there.
pub const MAX_FRAMES: u32 = 600;

/// A command being carried out.
pub struct Pending {
    /// The request.
    pub req: Request,
    /// Where the answer goes.
    pub reply: Sender<String>,
    /// Phases not applied yet.
    pub phases: VecDeque<Vec<Msg>>,
    /// The notice from before the command.
    pub before: Option<Notice>,
    /// Frames waited so far.
    pub frames: u32,
}

/// The window's side of the protocol.
pub struct WindowControl {
    /// Requests from the socket's connections.
    pub jobs: Receiver<Job>,
    /// The command being carried out.
    pub pending: Option<Pending>,
    /// What requests may change.
    pub policy: ControlPolicy,
    /// Where failures are logged.
    pub logs: Option<PathBuf>,
    /// A connection context into this window (for the script runner and the console).
    pub ctx: Option<crate::control_conn::ConnCtx>,
    /// Removes the control files when the window closes.
    pub guard: Option<crate::control_socket::ControlGuard>,
    /// The widget tree the frames report (`ui tree`, `ui find`, `ui click`).
    pub tree: Option<tree::Shared>,
    /// A widget command being carried out.
    pub ui: Option<ui::UiPending>,
}

/// Applies the messages of one phase to the model, collecting the effects they cause.
fn apply_phase(model: &mut Model, msgs: Vec<Msg>) -> Vec<Effect> {
    msgs.into_iter().flat_map(|m| apply(model, m)).collect()
}

/// Logs why a request failed and answers it with an error line.
fn fail(c: &WindowControl, model: &Model, req: &Request, reply: &Sender<String>, why: &str) {
    log_failure(c.logs.as_ref(), model.state.wall_ms, why);
    let _ = reply.send(err_line(&req.id, why));
}

/// Answers a finished command with its result, or with the error the result names.
fn finish(c: &WindowControl, model: &Model, p: Pending) {
    match result_for(&model.state, &p.req.cmd, &p.before) {
        Ok(v) => {
            let _ = p.reply.send(ok_line(&p.req.id, v));
        }
        Err(why) => fail(c, model, &p.req, &p.reply, &why),
    }
}

/// One frame of the protocol. `idle` says the worker had nothing to do and sent nothing since the
/// last frame. Returns the effects of the phase applied in this frame.
pub fn pump(
    c: &mut WindowControl,
    model: &mut Model,
    ctx: &egui::Context,
    idle: bool,
) -> Vec<Effect> {
    if let Some(u) = c.ui.take() {
        if let Some(tree) = c.tree.clone() {
            c.ui = ui::pump(&tree, ctx, idle, u, c.logs.as_ref(), model.state.wall_ms);
        }
        return Vec::new();
    }
    let Some(mut p) = c.pending.take() else {
        return start(c, model, ctx);
    };
    p.frames += 1;
    ctx.request_repaint();
    if !idle && p.frames < MAX_FRAMES {
        c.pending = Some(p);
        return Vec::new();
    }
    match p.phases.pop_front() {
        Some(phase) => {
            p.frames = 0;
            let effects = apply_phase(model, phase);
            c.pending = Some(p);
            effects
        }
        None => {
            finish(c, model, p);
            Vec::new()
        }
    }
}
