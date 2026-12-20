//! The resize step of a `ui resize` command. A desktop ignores a size asked for while the window is maximised, so
//! the window first leaves that state, and the size is set once the window reports it is no longer maximised.

use eframe::egui;
use serde_json::json;

use crate::control_window::PHASE_WAIT;
use crate::control_window::ui::{Next, UiPending};

/// Sets the window to `w` by `h` points. While the window is maximised it waits; after the wait it is refused.
pub(super) fn resize(ctx: &egui::Context, p: &mut UiPending, w: u32, h: u32, now: u64) -> Next {
    let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    if !maximized {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            w as f32, h as f32,
        )));
        return Next::Done(Ok(json!({"size": [w, h]})));
    }
    if p.since.elapsed() >= PHASE_WAIT {
        let why = "the window stays maximised, so the desktop does not take the size asked for"
            .to_owned();
        return Next::Done(Err(why));
    }
    if p.acted.is_none() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        p.acted = Some(json!({"size": [w, h]}));
    }
    p.after = now + 1;
    Next::Wait
}
