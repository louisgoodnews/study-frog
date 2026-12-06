//! The `[appearance]` table as text: only the settings that differ from the defaults are written.

use studyfrog_core::appearance::{
    Appearance, accent_name, appearance_default, density_name, start_name, theme_name,
};

use crate::values::toml_string;

/// The table as text, or nothing when every setting is the default.
pub(crate) fn render(a: &Appearance) -> String {
    let d = appearance_default();
    let mut lines: Vec<String> = Vec::new();
    let mut add = |on: bool, line: String| {
        if on {
            lines.push(line);
        }
    };
    add(
        a.theme != d.theme,
        format!("theme = \"{}\"", theme_name(a.theme)),
    );
    add(a.zoom != d.zoom, format!("zoom = {}", a.zoom));
    add(a.text != d.text, format!("text_size = {}", a.text));
    add(
        a.density != d.density,
        format!("density = \"{}\"", density_name(a.density)),
    );
    add(
        a.accent != d.accent,
        format!("accent = \"{}\"", accent_name(a.accent)),
    );
    add(a.high_contrast, "high_contrast = true".to_owned());
    add(a.reduced_motion, "reduced_motion = true".to_owned());
    add(
        a.start != d.start,
        format!("start_screen = \"{}\"", start_name(a.start)),
    );
    if let Some(s) = &a.last_screen {
        add(true, format!("last_screen = {}", toml_string(s)));
    }
    add(a.sidebar_folded, "sidebar_folded = true".to_owned());
    add(a.zen_in_runs, "zen_in_runs = true".to_owned());
    add(!a.remember_window, "remember_window = false".to_owned());
    if let Some(w) = a.window {
        add(true, format!("window_width = {}", w.width));
        add(true, format!("window_height = {}", w.height));
        add(w.x.is_some(), format!("window_x = {}", w.x.unwrap_or(0)));
        add(w.y.is_some(), format!("window_y = {}", w.y.unwrap_or(0)));
        add(w.maximized, "window_maximized = true".to_owned());
    }
    if lines.is_empty() {
        return String::new();
    }
    format!("\n[appearance]\n{}\n", lines.join("\n"))
}
