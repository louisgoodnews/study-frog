use super::gesture::{pinch_percent, shifted_offset};
use super::touch_layout::min_height;
use super::*;
use eframe::egui::Vec2;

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
