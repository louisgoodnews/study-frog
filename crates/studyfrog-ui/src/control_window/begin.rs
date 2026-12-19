//! Begins the next command in the window: takes a request from the socket, checks it, and either asks
//! for a picture, hands a widget command to the widget path, or applies the command's first phase.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::time::Instant;

use eframe::egui;

use crate::control_cmd::{Command, Request, allowed};
use crate::control_conn::Job;
use crate::control_plan::plan_for;
use crate::control_reply::{err_line, ok_line};
use crate::effect::Effect;
use crate::model::Model;
use crate::msg::Msg;

use super::{Pending, WindowControl, apply_phase, fail, shots, ui};

/// Ask the window for a picture and answer once it is written, or with an error when no frame takes it in time.
fn screenshot(c: &mut WindowControl, ctx: &egui::Context, req: Request, reply: Sender<String>, path: PathBuf) {
    let done = Arc::new(AtomicBool::new(false));
    let (id, flag, answer_to) = (req.id.clone(), done.clone(), reply.clone());
    let callback = egui::ScreenshotCallback::new(move |image| {
        let line = match crate::app_shot::save(&path, &image) {
            Ok(()) => ok_line(&req.id, serde_json::json!({"written": path})),
            Err(e) => err_line(&req.id, &format!("{}: {e}", path.display())),
        };
        shots::answer(&flag, &answer_to, line);
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
    c.shots.push(shots::Shot {
        id,
        reply,
        since: Instant::now(),
        done,
    });
}

/// Takes the next request from the socket and starts it; the effects of its first phase are returned.
pub(super) fn start(c: &mut WindowControl, model: &mut Model, ctx: &egui::Context) -> Vec<Effect> {
    let (req, reply, policy) = match c.jobs.try_recv() {
        Ok(Job::Run(req, reply)) => (req, reply, c.policy),
        Ok(Job::RunScoped(req, reply, policy)) => (req, reply, policy),
        _ => return Vec::new(),
    };
    if let Err(why) = allowed(&policy, &req.cmd) {
        fail(c, model, &req, &reply, &why);
        return Vec::new();
    }
    if let Command::Screenshot(path) = &req.cmd {
        let path = path.clone();
        screenshot(c, ctx, req, reply, path);
        return Vec::new();
    }
    if let (Command::Ui(cmd), Some(tree)) = (&req.cmd, c.tree.clone()) {
        let cmd = cmd.clone();
        c.ui = Some(ui::start(&tree, ctx, req, reply, cmd, policy));
        return Vec::new();
    }
    let mut phases: VecDeque<Vec<Msg>> = match plan_for(&model.state, &req.cmd) {
        Ok(plan) => plan.into(),
        Err(why) => {
            fail(c, model, &req, &reply, &why);
            return Vec::new();
        }
    };
    let before = model.state.notice.clone();
    let effects = phases
        .pop_front()
        .map_or_else(Vec::new, |p| apply_phase(model, p));
    c.pending = Some(Pending {
        req,
        reply,
        phases,
        before,
        frames: 0,
        started: Instant::now(),
        phase: Instant::now(),
    });
    effects
}
