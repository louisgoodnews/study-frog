//! One frame of the capture: going to the screen, waiting for its pictures, and writing the PNG when it arrives.

use eframe::egui;

use super::go::go;
use super::shot::{DRAW, SETTLE, START, Shot};
use crate::model::{Model, apply};
use crate::msg::{Msg, MsgRehearsal};

/// Writes the captured picture to `path` as a PNG.
pub(crate) fn save(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    let [w, h] = image.size;
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    let buffer = image::RgbaImage::from_raw(w as u32, h as u32, rgba)
        .ok_or("the picture has a wrong size")?;
    buffer.save(path).map_err(|e| e.to_string())
}

/// One frame of the capture: go to the screen, ask for the picture, write it when it arrives, then close.
pub(crate) fn step(
    shot: &mut Shot,
    model: &mut Model,
    ui: &egui::Ui,
) -> Vec<crate::effect::Effect> {
    shot.frames += 1;
    if let Some(t) = shot.theme {
        model.state.app.appearance.theme = t;
    }
    let ctx = ui.ctx();
    ctx.request_repaint();
    super::window::fit_window(shot, ctx);
    let mut effects = Vec::new();
    if let (SETTLE, Some(name)) = (shot.frames, shot.screen.clone()) {
        effects = go(model, &name);
    }
    let name = shot.screen.as_deref().unwrap_or("");
    if shot.frames == SETTLE + START
        && matches!(name, "run" | "run-answer" | "exam" | "exam-result")
    {
        effects = apply(model, Msg::Rehearsal(MsgRehearsal::StartRunClicked));
    }
    if shot.frames == SETTLE + START {
        effects.extend(super::recall::later(model, name));
    }
    if shot.frames > SETTLE + START && shot.frames < SETTLE + DRAW - 8 {
        effects.extend(super::exam::play(model, name));
        effects.extend(super::recall::play(model, name));
        effects.extend(super::pdf::ink_draw(model, name));
        effects.extend(super::pdf::review_open(model, name));
    }
    if shot.frames == SETTLE + DRAW && super::pdf::waiting(model, shot.waited) {
        shot.frames -= 1; // the PDF's pictures are still being drawn by the worker
        shot.waited += 1;
    } else if shot.frames == SETTLE + DRAW {
        let (path, done) = (shot.path.clone(), ctx.clone());
        let callback = egui::ScreenshotCallback::new(move |image| {
            match save(&path, &image) {
                Ok(()) => eprintln!("screenshot: wrote {}", path.display()),
                Err(e) => eprintln!("screenshot: {e}"),
            }
            done.send_viewport_cmd(egui::ViewportCommand::Close);
        });
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
    }
    effects
}
