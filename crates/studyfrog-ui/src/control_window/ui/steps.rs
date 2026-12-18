//! The steps of a widget command: read the frame's tree, queue a click, a pointer scroll or a resize,
//! and answer the caller. Pure apart from the queue, the input and the reply channel.

use std::path::PathBuf;

use eframe::egui;
use serde_json::{Value, json};

use super::{Next, UiPending, destructive};
use crate::control_cmd::ui::UiCmd;
use crate::control_engine::log_failure;
use crate::control_reply::ui::{Widget, click_request, find_json, pick, tree_json};
use crate::control_reply::{err_line, ok_line};
use crate::control_window::tree::{self, Shared};

mod scroll;

use scroll::scroll;

/// The click's answer: the role, label, value and enabled flag of the widget clicked.
fn widget_value(w: &Widget) -> Value {
    json!({"clicked": {"role": w.role, "label": w.label, "value": w.value, "enabled": w.enabled}})
}

/// The click: pick the widget, queue the click, then wait for the frame that took it.
fn click(
    tree: &Shared,
    p: &mut UiPending,
    frame: &egui::accesskit::TreeUpdate,
    label: &str,
    now: u64,
) -> Next {
    if let Some(done) = p.acted.take() {
        return Next::Done(Ok(done));
    }
    let w = match pick(frame, label) {
        Ok(w) => w,
        Err(why) => return Next::Done(Err(why)),
    };
    if destructive(&w.label) && !p.policy.allow_destructive {
        let why = format!(
            "the widget {} deletes or discards: destructive commands are switched off (start with --control-allow-destructive)",
            w.label
        );
        return Next::Done(Err(why));
    }
    tree::queue_click(tree, click_request(w.id));
    p.acted = Some(widget_value(&w));
    // The frame that takes the click is drawn after this one; its tree is the next copy after that.
    p.after = now + 1;
    Next::Wait
}

/// One step of a pending command against the latest tree: the answer, or a wait for the action.
pub(super) fn advance(tree: &Shared, ctx: &egui::Context, p: &mut UiPending, now: u64) -> Next {
    if let UiCmd::Resize(w, h) = p.cmd {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            w as f32, h as f32,
        )));
        return Next::Done(Ok(json!({"size": [w, h]})));
    }
    let Some(frame) = tree::latest(tree) else {
        return Next::Done(Err("no widget tree was drawn yet".to_owned()));
    };
    match p.cmd.clone() {
        UiCmd::Tree => Next::Done(Ok(tree_json(&frame))),
        UiCmd::Find(label) => Next::Done(find_json(&frame, &label)),
        UiCmd::Click(label) => click(tree, p, &frame, &label, now),
        UiCmd::Scroll { label, points } => scroll(tree, p, &frame, &label, points, now),
        UiCmd::Resize(..) => Next::Wait,
    }
}

/// Ends a widget command: stops the tree copies, turns the accesskit off and sends the reply line.
pub(super) fn finish(
    tree: &Shared,
    ctx: &egui::Context,
    p: UiPending,
    result: Result<Value, String>,
    logs: Option<&PathBuf>,
    wall_ms: i64,
) {
    tree::want(tree, false);
    ctx.disable_accesskit();
    let line = match result {
        Ok(v) => ok_line(&p.req.id, v),
        Err(why) => {
            log_failure(logs, wall_ms, &why);
            err_line(&p.req.id, &why)
        }
    };
    let _ = p.reply.send(line);
}
