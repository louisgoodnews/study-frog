use studyfrog_pdf::crop::{compute_crop_rect, normalized_to_points, points_to_normalized};

#[test]
fn compute_crop_rect_drag_directions() {
    let page = (612.0, 792.0);

    // Top-left to bottom-right
    let rect1 = compute_crop_rect((100.0, 150.0), (300.0, 450.0), page);
    assert_eq!(rect1, (100.0, 150.0, 200.0, 300.0));

    // Bottom-right to top-left
    let rect2 = compute_crop_rect((300.0, 450.0), (100.0, 150.0), page);
    assert_eq!(rect2, (100.0, 150.0, 200.0, 300.0));

    // Top-right to bottom-left
    let rect3 = compute_crop_rect((300.0, 150.0), (100.0, 450.0), page);
    assert_eq!(rect3, (100.0, 150.0, 200.0, 300.0));

    // Bottom-left to top-right
    let rect4 = compute_crop_rect((100.0, 450.0), (300.0, 150.0), page);
    assert_eq!(rect4, (100.0, 150.0, 200.0, 300.0));
}

#[test]
fn compute_crop_rect_clamping_and_zero_area() {
    let page = (500.0, 500.0);

    // Start or current outside bounds
    let clamped = compute_crop_rect((-50.0, -100.0), (600.0, 700.0), page);
    assert_eq!(clamped, (0.0, 0.0, 500.0, 500.0));

    // Click without drag
    let zero = compute_crop_rect((100.0, 200.0), (100.0, 200.0), page);
    assert_eq!(zero, (100.0, 200.0, 0.0, 0.0));

    // Degenerate page bounds
    let degen = compute_crop_rect((10.0, 10.0), (20.0, 20.0), (-100.0, 0.0));
    assert_eq!(degen, (0.0, 0.0, 0.0, 0.0));
}

#[test]
fn normalized_points_conversions() {
    let page = (1000.0, 800.0);
    let pts = (100.0, 200.0, 500.0, 400.0);
    let norm = points_to_normalized(pts, page);
    assert_eq!(norm, (0.1, 0.25, 0.5, 0.5));
    let roundtrip = normalized_to_points(norm, page);
    assert_eq!(roundtrip, pts);
}
