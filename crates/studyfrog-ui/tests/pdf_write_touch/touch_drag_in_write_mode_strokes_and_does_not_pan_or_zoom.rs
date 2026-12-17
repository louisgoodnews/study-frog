use super::*;

#[test]
pub(super) fn touch_drag_in_write_mode_strokes_and_does_not_pan_or_zoom() {
    let mut f = writing("write-touch-stroke");
    let before = page_rect(&mut f);
    let start = VISIBLE;
    let d = egui::vec2(-80.0, -50.0);
    let via = [start + d / 4.0, start + d / 2.0, start + d];
    let strokes_before = view(&f).ink.len();
    play(&mut f, finger_drag(1, start, &via));
    assert_eq!(
        view(&f).ink.len(),
        strokes_before + 1,
        "the drag wrote one stroke"
    );
    assert_eq!(
        view(&f).zoom,
        Zoom::Percent(200),
        "a touch drag does not zoom"
    );
    let after = page_rect(&mut f);
    assert!(
        (after.min - before.min).abs().max_elem() < 1.0,
        "the page did not pan: moved {:?}",
        after.min - before.min
    );
    assert!(view(&f).selection.is_empty(), "write mode selects no words");
}

#[test]
pub(super) fn touch_stroke_records_the_touch_pointer_type() {
    let mut f = writing("write-touch-kind");
    let start = VISIBLE;
    play(
        &mut f,
        finger_drag(1, start, &[start + egui::vec2(-40.0, -20.0)]),
    );
    let last = view(&f).ink.last().cloned().expect("a stroke");
    assert_eq!(last.pointer, Some(PointerKind::Touch));
}

#[test]
pub(super) fn mouse_stroke_records_the_mouse_pointer_type() {
    let mut f = writing("write-mouse-kind");
    let start = VISIBLE;
    let path = [
        start,
        start + egui::vec2(-30.0, -10.0),
        start + egui::vec2(-60.0, -20.0),
    ];
    play(&mut f, mouse(&path, true));
    let last = view(&f).ink.last().cloned().expect("a stroke");
    assert_eq!(last.pointer, Some(PointerKind::Mouse));
}

#[test]
pub(super) fn a_second_finger_ends_the_stroke_and_adds_no_point() {
    let mut f = writing("write-second-finger");
    let before = page_rect(&mut f);
    let start = VISIBLE;
    let first = [
        start + egui::vec2(-20.0, 0.0),
        start + egui::vec2(-40.0, 0.0),
    ];
    let mut frames = vec![touch(1, TouchPhase::Start, start)];
    frames.push(touch(1, TouchPhase::Move, first[0]));
    frames.push(touch(1, TouchPhase::Move, first[1]));
    // A second finger lands, then the first keeps moving far to the right.
    let far = start + egui::vec2(300.0, 0.0);
    frames.push(touch(2, TouchPhase::Start, far));
    frames.push(touch(1, TouchPhase::Move, far + egui::vec2(10.0, 0.0)));
    frames.push(touch(1, TouchPhase::Move, far + egui::vec2(40.0, 0.0)));
    frames.push(touch(2, TouchPhase::End, far));
    frames.push(touch(1, TouchPhase::End, far + egui::vec2(40.0, 0.0)));
    let before_count = view(&f).ink.len();
    play(&mut f, frames);
    let v = view(&f);
    assert_eq!(
        v.ink.len(),
        before_count + 1,
        "one stroke, ended by the second finger"
    );
    let stroke = v.ink.last().expect("a stroke");
    // Points are in page points. The first finger went left of `start` only, so every point is at
    // or left of it; the moves after the second finger are 300 px (about 112 pt) to the right.
    let logical = 2.0 * 96.0 / 72.0;
    let start_x = (start.x - before.min.x) / logical;
    assert!(
        stroke.points.iter().all(|p| p.x <= start_x + 1.0),
        "a point from after the second finger was added: {:?} (start at {start_x})",
        stroke.points
    );
    assert_eq!(
        v.zoom,
        Zoom::Percent(200),
        "a second finger does not zoom in write mode"
    );
}
