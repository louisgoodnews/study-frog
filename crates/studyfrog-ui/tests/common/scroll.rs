//! Mouse-wheel scrolling for the headless view tests.
use eframe::egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, pos2, vec2};

/// Turns the wheel over the middle of the window by `dy` points (negative scrolls down), then runs
/// two frames, so a view that is below the fold (such as the PDF section under the items panel) is
/// scrolled into place before a test clicks it.
pub fn wheel_down<S>(h: &mut egui_kittest::Harness<'_, S>, dy: f32) {
    h.input_mut().events.extend([
        Event::PointerMoved(pos2(500.0, 400.0)),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, dy),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.run_steps(2);
}
