//! Icon buttons for the top bar: drawn with shapes or a symbol, named for assistive technology.

mod shapes;
mod strokes;

use eframe::egui::{self, Response, Role, Sense, WidgetInfo, vec2};

use self::strokes::paint;

/// Which picture an icon button shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    /// A window with a side panel.
    Sidebar,
    /// A grid of four squares.
    Grid,
    /// A bell.
    Bell,
    /// A cog.
    Gear,
    /// A head and shoulders.
    Person,
    /// A question mark.
    Help,
    /// A cross.
    Close,
    /// An arrow pointing left.
    Back,
    /// An arrow pointing right.
    Forward,
    /// A clock face.
    History,
    /// A stopwatch.
    Timer,
    /// Four corners around an empty middle: Zen mode.
    Focus,
}

/// The side length of an icon button, in points.
const SIZE: f32 = 32.0;

/// A square icon button. `active` keeps it highlighted (its menu is open). The name is what a
/// screen reader announces.
pub fn icon_button(ui: &mut egui::Ui, glyph: Glyph, name: &str, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::click());
    let visuals = ui.style().interact(&response);
    if active || response.hovered() || response.has_focus() {
        let fill = if active {
            ui.visuals().widgets.active.weak_bg_fill
        } else {
            visuals.weak_bg_fill
        };
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    paint(ui, rect, glyph, visuals.text_color());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_text(crate::view::tips::for_name(name))
}
