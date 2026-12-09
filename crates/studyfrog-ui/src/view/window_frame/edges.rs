//! The window's edges and title bar: dragging the top bar moves the window, a double-click maximises it, and the
//! band at each edge shows the resize cursor and resizes the window. Handed to the window manager, not drawn.

use eframe::egui::{self, CursorIcon, Pos2, Rect, ResizeDirection, Sense, Stroke, ViewportCommand};

use crate::theme::palette_of;

use super::EDGE;
use super::maximized;

/// Make the bar behind its buttons drag the window, and a double-click maximise or restore it. Call it first
/// in the bar, before the buttons, so that they stay on top of it.
pub fn drag_area(ui: &mut egui::Ui, rect: Rect) {
    let r = ui.interact(
        rect,
        ui.make_persistent_id("titlebar-drag"),
        Sense::click_and_drag(),
    );
    let ctx = ui.ctx();
    if r.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized(ctx)));
    } else if r.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// The resize direction for a pointer position at the window edge, if it is at an edge.
fn direction_at(pos: Pos2, screen: Rect) -> Option<ResizeDirection> {
    let (l, r) = (
        pos.x - screen.left() <= EDGE,
        screen.right() - pos.x <= EDGE,
    );
    let (t, b) = (
        pos.y - screen.top() <= EDGE,
        screen.bottom() - pos.y <= EDGE,
    );
    Some(match (l, r, t, b) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::West,
        (_, true, ..) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        (.., true) => ResizeDirection::South,
        _ => return None,
    })
}

/// The mouse cursor that shows a resize direction.
fn cursor(d: ResizeDirection) -> CursorIcon {
    match d {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

/// The thin outline of the window and the resizing at its edges (not while maximised).
pub fn frame(ui: &egui::Ui) {
    let ctx = ui.ctx();
    if maximized(ctx) {
        return;
    }
    let screen = ctx.content_rect();
    let border = palette_of(ui).border;
    ui.painter().rect_stroke(
        screen,
        0.0,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let Some(direction) = direction_at(pos, screen) else {
        return;
    };
    ctx.set_cursor_icon(cursor(direction));
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}
