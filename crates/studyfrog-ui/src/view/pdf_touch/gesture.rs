//! The pure maths of a touch gesture on the page: the gesture read from the input, the zoom it
//! asks for, and the scroll offset that keeps the point under the fingers in place.
use eframe::egui::{self, InputState, Pos2, Vec2};

use super::{ZOOM_MAX, ZOOM_MIN};
use crate::pdf_types::{PdfView, Zoom};
use crate::view::pdf_page::POINT_PX;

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
