use super::*;

#[test]
pub(super) fn touch_layout_every_viewer_control_is_at_least_44_points() {
    let (_d, model, _w) = viewer("touch-targets");
    let mut h = harness(model);
    touch_once(&mut h);
    h.get_by_label("More…").click();
    h.run_steps(3);
    h.get_by_label("Panels…").click();
    h.run_steps(3);

    let shown = controls(&h);
    assert!(
        shown.len() >= 30,
        "the viewer shows its controls: {shown:?}"
    );
    for (name, w, ht) in &shown {
        assert!(
            *w >= TOUCH_MIN && *ht >= TOUCH_MIN,
            "touch layout: {name:?} is {w} x {ht} pt, below {TOUCH_MIN} pt"
        );
    }
}

#[test]
pub(super) fn desktop_layout_keeps_the_density_height() {
    let (_d, model, _w) = viewer("desktop-targets");
    let mut h = harness(model);
    h.run_steps(3);

    let previous = controls(&h)
        .into_iter()
        .find(|(n, _, _)| n == "Previous")
        .expect("the Previous button is shown")
        .2;
    assert!(
        previous < TOUCH_MIN,
        "without touch the button keeps its density height, not {previous} pt"
    );
}

#[test]
pub(super) fn desktop_layout_colour_swatches_are_24_points() {
    // BUG-0062: DEC-0008 sets a 24 pt floor for controls; the desktop swatches were 22 pt.
    let (_d, model, _w) = viewer("desktop-swatches");
    let mut h = harness(model);
    h.run_steps(3);

    let swatches: Vec<(String, f32, f32)> = controls(&h)
        .into_iter()
        .filter(|(n, _, _)| n.starts_with("Colour "))
        .collect();
    assert!(
        swatches.len() >= 5,
        "the viewer shows its colour swatches: {swatches:?}"
    );
    for (name, w, ht) in &swatches {
        assert!(
            (*w - 24.0).abs() < 0.5 && (*ht - 24.0).abs() < 0.5,
            "desktop layout: {name:?} is {w} x {ht} pt, not 24 pt"
        );
    }
}
