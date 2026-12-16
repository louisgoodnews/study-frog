//! The touch layout of the viewer's controls: whether it is on for the session, and the sizes and
//! helpers that make controls at least `TOUCH_MIN` high and wide when it is.
use eframe::egui::{self, Event};

/// The least height and width of a touch control, in points (DEC-0008, WCAG 2.5.5 and Apple's 44 pt).
pub const TOUCH_MIN: f32 = 44.0;

/// The memory key of the touch layout flag, kept in the egui context's temporary data.
fn layout_key() -> egui::Id {
    egui::Id::unique("pdf-touch-layout")
}

/// Record this frame's touches. `remembered` is the saved `touch_seen`: when set, the layout is on
/// before any touch. Returns `true` only on the frame a touch first turns it on, so it is stored once.
pub fn observe(ctx: &egui::Context, remembered: bool) -> bool {
    let touched = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Touch { .. })));
    let was_on = remembered || active(ctx);
    if remembered || touched {
        ctx.data_mut(|d| d.insert_temp(layout_key(), true));
    }
    touched && !was_on
}

/// Whether the touch layout is on for this session.
pub fn active(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(layout_key()))
        .unwrap_or(false)
}

/// The control height for a layout: the density height, or at least `TOUCH_MIN` in the touch layout.
pub fn min_height(base: f32, touch: bool) -> f32 {
    if touch { base.max(TOUCH_MIN) } else { base }
}

/// A button whose width is at least `TOUCH_MIN` in the touch layout. Its height comes from the scope.
pub fn button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let min = if active(ui.ctx()) {
        egui::vec2(TOUCH_MIN, 0.0)
    } else {
        egui::Vec2::ZERO
    };
    ui.add(egui::Button::new(text).min_size(min)) // hover: from the caller
}

/// Adds `w` at the height of a control, and `TOUCH_MIN` wide in the touch layout. For widgets with
/// no minimum-size setting, such as the page number.
pub fn add_wide(ui: &mut egui::Ui, w: impl egui::Widget) -> egui::Response {
    if active(ui.ctx()) {
        let h = ui.spacing().interact_size.y;
        ui.add_sized(egui::vec2(TOUCH_MIN, h), w)
    } else {
        ui.add(w)
    }
}

/// Run `add` in a child of `ui` whose controls are at least `TOUCH_MIN` high in the touch layout.
/// Menu popups start from the app's style, so each popup's contents need their own call.
pub fn scope<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let touch = active(ui.ctx());
    ui.scope(|ui| {
        let h = &mut ui.spacing_mut().interact_size.y;
        *h = min_height(*h, touch);
        add(ui)
    })
    .inner
}
