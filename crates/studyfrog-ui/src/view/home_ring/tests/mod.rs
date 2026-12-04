use super::*;
use crate::theme::palette;
use eframe::egui::{Vec2, pos2};

#[test]
fn fraction_is_done_over_total_and_clamped() {
    assert_eq!(fraction(0, 0), 0.0);
    assert_eq!(fraction(3, 4), 0.75);
    assert_eq!(fraction(9, 4), 1.0);
}

#[test]
fn a_full_arc_returns_to_the_top() {
    let c = pos2(0.0, 0.0);
    let pts = arc_points(c, 10.0, 1.0, 8);
    assert_eq!(pts.len(), 9);
    assert!((pts[0].x - 0.0).abs() < 1e-4 && (pts[0].y + 10.0).abs() < 1e-4);
    assert!((pts[8].x - 0.0).abs() < 1e-3 && (pts[8].y + 10.0).abs() < 1e-3);
}

#[test]
fn a_half_arc_ends_at_the_bottom() {
    let pts = arc_points(pos2(0.0, 0.0), 10.0, 0.5, 4);
    let last = pts.last().copied().unwrap_or(pos2(0.0, 0.0));
    assert!(last.x.abs() < 1e-3 && (last.y - 10.0).abs() < 1e-3);
}

#[test]
fn the_gradient_mesh_has_two_triangles_and_both_colours() {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(10.0, 4.0));
    let (from, to) = (palette(false).background, palette(true).background);
    let mesh = gradient_mesh(rect, from, to);
    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.indices.len(), 6);
    assert_eq!(mesh.vertices[0].color, from);
    assert_eq!(mesh.vertices[1].color, to);
}
