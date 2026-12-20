//! The window to open at start-up: the size asked for, or the remembered or the default one.

use eframe::egui;
use studyfrog_i18n::{load_embedded, t};

use super::RunOptions;

/// The window to open: the size asked for, else the remembered one (when remembering is on and it can be read), else the
/// screen (maximised); the remembered place and maximised state go with it.
pub(super) fn viewport_for(options: &RunOptions) -> egui::ViewportBuilder {
    let saved = crate::window_watch::saved_appearance();
    let remembered = options
        .size
        .is_none()
        .then_some(saved.window)
        .flatten()
        .filter(|_| saved.remember_window);
    let (w, h) = match (options.size, remembered) {
        (Some(size), _) => size,
        (None, Some(r)) => (r.width as f32, r.height as f32),
        (None, None) => (960.0, 640.0),
    };
    let mut view = egui::ViewportBuilder::default()
        .with_inner_size([w, h])
        .with_min_inner_size([640.0, 420.0])
        .with_decorations(false)
        .with_title(window_title());
    // The approved 48 by 48 favicon raster (`STORY-0331`): legible in the title bar and the task switcher.
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!(
        "../../../../packaging/studyfrog-favicon-48.png"
    )) {
        view = view.with_icon(icon);
    }
    match remembered {
        Some(r) => {
            if let (Some(x), Some(y)) = (r.x, r.y) {
                view = view.with_position([x as f32, y as f32]);
            }
            view = view.with_maximized(r.maximized);
        }
        // First start, or no size remembered: fill the screen, unless a size was asked for on the command line.
        None if options.size.is_none() => view = view.with_maximized(true),
        None => {}
    }
    view
}

/// The frames (by count from the start) in which a window started with `--size` is put back to that size.
const FIT_FRAMES: std::ops::RangeInclusive<u64> = 2..=40;

/// Keeps a window started with `--size` at the size asked for. A desktop may maximise a new window whose asked size is
/// at or above its work area, so the window opens at another size; the screenshot path does the same
/// (`app_shot/window.rs`), and this is the path of a plain start.
pub(super) fn fit_start(size: Option<(f32, f32)>, ctx: &egui::Context) {
    let Some((w, h)) = size else { return };
    if !FIT_FRAMES.contains(&ctx.cumulative_frame_nr()) {
        return;
    }
    let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    let now = ctx.content_rect().size();
    if maximized {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
    } else if (now.x - w).abs() > 0.5 || (now.y - h).abs() > 0.5 {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
    }
}

/// The window's title: the product name from the English catalogue. It is set before the first frame, so the
/// language setting is not read yet; the name is the same in every language (TASK-0373).
fn window_title() -> String {
    load_embedded("en")
        .map(|c| t(&c, "app-name").into_owned())
        .unwrap_or_default()
}
