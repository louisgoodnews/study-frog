//! Keeps the window at the size a screenshot asks for (`--size`), so that the picture is the layout asked for.

use eframe::egui;

use super::shot::{SETTLE, Shot};

/// The first frames in which the window is put back to the size asked for, before the screen is set up.
const FIT_FRAMES: std::ops::RangeInclusive<u32> = 2..=SETTLE;

/// Restore the window to the requested size (`--size`, in points). A desktop may maximise a new window whose
/// asked size is near the screen's work area, so the picture would show another layout; un-maximising and
/// setting the size again keeps the picture at the size asked for.
pub(in crate::app_shot) fn fit_window(shot: &Shot, ctx: &egui::Context) {
    let Some((w, h)) = shot.size else { return };
    if !FIT_FRAMES.contains(&shot.frames) {
        return;
    }
    let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    let now = ctx.content_rect().size();
    if maximized {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
    } else if now.x.round() as u32 != w || now.y.round() as u32 != h {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            w as f32, h as f32,
        )));
    }
}
