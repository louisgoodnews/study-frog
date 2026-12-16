//! egui's own style for the theme: the visuals of a theme and a look, and the widget outlines they use.

use eframe::egui::{Color32, CornerRadius, Stroke, Visuals, style::WidgetVisuals};

use super::Look;
use super::colour::tint;
use super::lookup::palette_with;

/// The corner radius of the controls, in points.
const RADIUS: u8 = 8;

/// The visuals of one widget state: its fill, its edge and its text colour, with the theme's corner radius.
fn widget(fill: Color32, edge: Color32, text: Color32) -> WidgetVisuals {
    WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, edge),
        corner_radius: CornerRadius::same(RADIUS),
        fg_stroke: Stroke::new(1.0, text),
        expansion: 0.0,
    }
}

/// egui's visuals for a theme and a look.
pub(crate) fn visuals(dark: bool, look: Look) -> Visuals {
    let p = palette_with(dark, look);
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = p.panel;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = p.background;
    v.faint_bg_color = tint(p.text, 8);
    v.code_bg_color = p.background;
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.danger;
    v.warn_fg_color = p.warning;
    // The selected fill is the accent at a low opacity; on the dark panels it needs more of it to stand out from an
    // unselected button (BUG-0061). The light theme keeps its opacity.
    v.selection.bg_fill = tint(p.accent, if dark { 150 } else { 90 });
    v.selection.stroke = Stroke::new(1.0, p.accent);
    let w = &mut v.widgets;
    // Standard contrast draws controls by fill alone (their edge is the fill colour, so text fields keep a quiet
    // ring); high contrast keeps strong outlines. Hover and focus outlines never change a control's size.
    let edge = if look.high_contrast {
        p.border
    } else {
        p.surface_hover
    };
    w.noninteractive = widget(p.panel, p.border, p.text);
    w.inactive = widget(p.surface_hover, edge, p.text);
    w.hovered = widget(p.surface_hover, p.accent, p.text);
    w.active = widget(tint(p.accent, 70), p.accent, p.text);
    w.open = widget(p.surface_hover, edge, p.text);
    v
}
