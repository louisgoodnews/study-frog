//! Unit tests of the crop drag geometry. They need no display: the rectangles are plain numbers.

use super::*;

/// A picture shown at 100 by 50 points, at (100, 50), of 200 by 100 pixels: two pixels per point.
fn shown() -> Rect {
    Rect::from_min_size(pos2(100.0, 50.0), vec2(100.0, 50.0))
}

/// The size in pixels of the picture the tests show: 200 by 100.
const PIXELS: [u32; 2] = [200, 100];

/// The two corners of the shown picture map to the corners of the picture in pixels.
#[test]
fn corners_map_to_the_picture_corners() {
    let p = to_pixels(pos2(100.0, 50.0), shown(), PIXELS);
    assert_eq!(p, Some(pos2(0.0, 0.0)));
    let q = to_pixels(pos2(200.0, 100.0), shown(), PIXELS);
    assert_eq!(q, Some(pos2(200.0, 100.0)));
}

/// A point outside the shown picture maps to the nearest corner of the picture.
#[test]
fn points_outside_the_picture_are_clamped() {
    let p = to_pixels(pos2(-500.0, -500.0), shown(), PIXELS);
    assert_eq!(p, Some(pos2(0.0, 0.0)));
    let q = to_pixels(pos2(5000.0, 5000.0), shown(), PIXELS);
    assert_eq!(q, Some(pos2(200.0, 100.0)));
}

/// A picture with no area on screen gives no pixel point and no crop.
#[test]
fn a_picture_without_area_maps_nothing() {
    let flat = Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 10.0));
    assert_eq!(to_pixels(pos2(1.0, 1.0), flat, PIXELS), None);
    assert_eq!(drag_box(pos2(0.0, 0.0), pos2(9.0, 9.0), flat, PIXELS), None);
}

/// A drag gives the rectangle between its start and end corners, in pixels.
#[test]
fn a_drag_gives_the_rectangle_between_its_corners() {
    // Screen (120, 70) is pixel (40, 40); screen (180, 90) is pixel (160, 80).
    let rect = drag_box(pos2(120.0, 70.0), pos2(180.0, 90.0), shown(), PIXELS);
    assert_eq!(
        rect,
        Some(CropBox {
            x: 40,
            y: 40,
            w: 120,
            h: 40
        })
    );
}

/// A drag from the bottom right to the top left gives the same rectangle as the reverse.
#[test]
fn a_drag_upwards_gives_the_same_rectangle() {
    let down = drag_box(pos2(120.0, 70.0), pos2(180.0, 90.0), shown(), PIXELS);
    let up = drag_box(pos2(180.0, 90.0), pos2(120.0, 70.0), shown(), PIXELS);
    assert_eq!(down, up);
}

/// A drag that runs past the picture is clamped to the whole picture.
#[test]
fn a_drag_past_the_picture_is_clamped_to_it() {
    let rect = drag_box(pos2(-50.0, -50.0), pos2(1000.0, 1000.0), shown(), PIXELS);
    assert_eq!(
        rect,
        Some(CropBox {
            x: 0,
            y: 0,
            w: 200,
            h: 100
        })
    );
}

/// A drag smaller than the minimum side gives no crop.
#[test]
fn a_drag_below_the_minimum_gives_nothing() {
    // One point is two pixels, under the eight-pixel minimum.
    let rect = drag_box(pos2(100.0, 50.0), pos2(101.0, 51.0), shown(), PIXELS);
    assert_eq!(rect, None);
}

/// A drag of exactly the minimum side is kept.
#[test]
fn a_drag_of_exactly_the_minimum_is_kept() {
    // Four points are eight pixels.
    let rect = drag_box(pos2(100.0, 50.0), pos2(104.0, 54.0), shown(), PIXELS);
    assert_eq!(
        rect,
        Some(CropBox {
            x: 0,
            y: 0,
            w: 8,
            h: 8
        })
    );
}

/// A picture smaller than the minimum may be cropped to its full size on each side.
#[test]
fn a_small_picture_may_be_cropped_to_its_full_side() {
    let tiny = [5, 5];
    let rect = drag_box(pos2(0.0, 0.0), pos2(300.0, 300.0), shown(), tiny);
    assert_eq!(
        rect,
        Some(CropBox {
            x: 0,
            y: 0,
            w: 5,
            h: 5
        })
    );
}

/// The screen rectangle of a crop box is the inverse of the drag that made it.
#[test]
fn the_screen_rectangle_of_a_box_is_its_inverse() {
    let rect = CropBox {
        x: 40,
        y: 40,
        w: 120,
        h: 40,
    };
    let screen = box_to_screen(rect, shown(), PIXELS);
    assert_eq!(
        screen,
        Some(Rect::from_min_size(pos2(120.0, 70.0), vec2(60.0, 20.0)))
    );
}

/// A picture with no pixels maps no crop box to the screen.
#[test]
fn a_picture_without_pixels_maps_no_box() {
    let rect = CropBox {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
    };
    assert_eq!(box_to_screen(rect, shown(), [0, 0]), None);
}
