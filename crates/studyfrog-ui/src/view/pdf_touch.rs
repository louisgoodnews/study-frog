//! Touch gestures on the PDF page: pinch to zoom and one-finger pan (STORY-0265), and the touch
//! layout of the viewer's controls (DEC-0008).
//!
//! The maths is pure: `read` turns the egui input into a `Gesture`, and the free functions turn a
//! gesture into a zoom percentage and a scroll offset. The page view applies the result for the
//! frame, so the zoom and the scroll move together and the point under the fingers stays put.

use eframe::egui::{self, Event, InputState, Pos2, Vec2};

use crate::pdf_types::{PdfView, ZOOM_STEPS, Zoom};
use crate::view::pdf_page::POINT_PX;

/// The smallest and largest zoom, in percent (25 and 400, the existing range).
pub const ZOOM_MIN: u32 = ZOOM_STEPS[0];
pub const ZOOM_MAX: u32 = ZOOM_STEPS[ZOOM_STEPS.len() - 1];

/// One frame of touch input over the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gesture {
    /// Proportional zoom of this frame: 1 is no change, below 1 pinches together.
    pub factor: f32,
    /// How far the fingers moved this frame, in points.
    pub translation: Vec2,
    /// Where the gesture is, relative to the top left of the scroll viewport (the pinch centre).
    pub anchor: Vec2,
}

/// The gesture for this frame, if egui reports touch: a pinch with two or more fingers, or a
/// drag with one finger. `None` when no touch is down, so the mouse and keyboard paths run.
pub fn read(input: &InputState, viewport_min: Pos2) -> Option<Gesture> {
    if let Some(m) = input.multi_touch() {
        return Some(Gesture {
            factor: m.zoom_delta,
            translation: m.translation_delta,
            anchor: m.center_pos - viewport_min,
        });
    }
    if input.any_touches() && input.pointer.primary_down() {
        let at = input.pointer.interact_pos().unwrap_or(viewport_min);
        return Some(Gesture {
            factor: 1.0,
            translation: input.pointer.delta(),
            anchor: at - viewport_min,
        });
    }
    None
}

/// The zoom percentage for a pinch of `factor` from `logical` pixels per point, clamped to the
/// existing range. `logical_per_percent` converts a percentage to logical pixels per point.
pub fn pinch_percent(logical: f32, factor: f32, logical_per_percent: f32) -> u32 {
    let wanted = logical * factor / logical_per_percent;
    (wanted.round().max(0.0) as u32).clamp(ZOOM_MIN, ZOOM_MAX)
}

/// The scroll offset that keeps the content point under `anchor` in place when the content is
/// scaled by `ratio` (new size over old size), then moved by the fingers' `translation`.
///
/// The content point under the anchor is `offset + anchor`; after scaling it is `(offset +
/// anchor) * ratio`, so the new offset is that minus the anchor, minus the translation.
pub fn shifted_offset(offset: Vec2, anchor: Vec2, ratio: f32, translation: Vec2) -> Vec2 {
    (offset + anchor) * ratio - anchor - translation
}

/// Where the scroll offset of the page is kept between frames, for a touch gesture to start from.
pub(crate) fn offset_key(ui: &egui::Ui) -> egui::Id {
    ui.make_persistent_id("pdf-page-offset")
}

/// The zoom and scroll offset for this frame when a touch gesture is on the page; `None` when
/// there is none, so the mouse and keyboard paths are untouched.
#[derive(Clone, Copy)]
pub(crate) struct TouchFrame {
    pub(crate) zoom: Zoom,
    pub(crate) offset: Vec2,
}

/// The scroll offset the page's scroll area had last frame.
pub(crate) fn scroll_offset(ui: &egui::Ui) -> Vec2 {
    ui.ctx()
        .data(|d| d.get_temp(offset_key(ui)))
        .unwrap_or(Vec2::ZERO)
}

/// The zoom and offset for this frame: a pinch changes the zoom about the fingers, a drag pans.
pub(crate) fn touch_frame(
    view: &PdfView,
    gesture: Option<Gesture>,
    prev: Vec2,
    now: f32,
    logical_at: impl Fn(Zoom) -> f32,
) -> Option<TouchFrame> {
    let g = gesture?;
    let zoom = if g.factor == 1.0 {
        view.zoom
    } else {
        Zoom::Percent(pinch_percent(now, g.factor, POINT_PX / 100.0))
    };
    let ratio = logical_at(zoom) / now.max(f32::MIN_POSITIVE);
    Some(TouchFrame {
        zoom,
        offset: shifted_offset(prev, g.anchor, ratio, g.translation),
    })
}

/// Whether a finger is on the page this frame or was dragging it last frame and lets go now.
/// The release frame of a finger pan must not select words, so the flag is kept until then.
pub(crate) fn touch_latched(ui: &egui::Ui, response: &egui::Response, touching: bool) -> bool {
    let key = ui.make_persistent_id("pdf-page-touch");
    let was = ui.ctx().data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let dragging = response.dragged() || response.drag_stopped();
    let now = touching || (was && dragging);
    ui.ctx()
        .data_mut(|d| d.insert_temp(key, now && !response.drag_stopped()));
    now
}

/// The least height and width of a touch control, in points (DEC-0008, WCAG 2.5.5 and Apple's 44 pt).
pub const TOUCH_MIN: f32 = 44.0;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_layout_raises_a_short_control_to_44_points() {
        assert_eq!(min_height(26.0, true), 44.0);
        assert_eq!(min_height(34.0, true), 44.0);
    }

    #[test]
    fn touch_layout_keeps_a_control_already_taller_than_44_points() {
        assert_eq!(min_height(48.0, true), 48.0);
    }

    #[test]
    fn desktop_layout_keeps_the_density_height() {
        assert_eq!(min_height(26.0, false), 26.0);
        assert_eq!(min_height(30.0, false), 30.0);
    }

    const PER_PERCENT: f32 = 96.0 / 72.0 / 100.0;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3
    }

    #[test]
    fn pinch_is_clamped_to_the_existing_range() {
        let at_100 = 100.0 * PER_PERCENT;
        assert_eq!(pinch_percent(at_100, 1.0, PER_PERCENT), 100);
        assert_eq!(pinch_percent(at_100, 100.0, PER_PERCENT), ZOOM_MAX);
        assert_eq!(pinch_percent(at_100, 0.001, PER_PERCENT), ZOOM_MIN);
        assert_eq!((ZOOM_MIN, ZOOM_MAX), (25, 400));
    }

    #[test]
    fn pinch_rounds_to_whole_percent() {
        let at_100 = 100.0 * PER_PERCENT;
        assert_eq!(pinch_percent(at_100, 1.5, PER_PERCENT), 150);
        assert_eq!(pinch_percent(at_100, 1.004, PER_PERCENT), 100);
    }

    #[test]
    fn point_under_the_fingers_stays_in_place() {
        let offset = Vec2::new(120.0, 40.0);
        let anchor = Vec2::new(300.0, 200.0);
        let next = shifted_offset(offset, anchor, 2.0, Vec2::ZERO);
        // The content point under the anchor before the zoom, scaled, minus the new offset,
        // is the anchor again.
        let before = offset + anchor;
        assert!(close(before * 2.0 - next, anchor));
    }

    #[test]
    fn pan_moves_the_offset_against_the_finger() {
        let offset = Vec2::new(10.0, 10.0);
        let next = shifted_offset(offset, Vec2::new(50.0, 50.0), 1.0, Vec2::new(-30.0, 5.0));
        assert!(close(next, Vec2::new(40.0, 5.0)));
    }

    #[test]
    fn a_stopped_zoom_does_not_jump() {
        // At the limit the ratio is 1, so only the translation moves the content.
        let offset = Vec2::new(77.0, 88.0);
        let next = shifted_offset(offset, Vec2::new(10.0, 10.0), 1.0, Vec2::ZERO);
        assert!(close(next, offset));
    }
}
