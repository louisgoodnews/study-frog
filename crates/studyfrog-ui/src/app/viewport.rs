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
    if let Ok(icon) =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../../packaging/studyfrog.png"))
    {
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

/// The window's title: the product name from the English catalogue. It is set before the first frame, so the
/// language setting is not read yet; the name is the same in every language (TASK-0373).
fn window_title() -> String {
    load_embedded("en")
        .map(|c| t(&c, "app-name").into_owned())
        .unwrap_or_default()
}
