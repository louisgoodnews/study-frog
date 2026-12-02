#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0266: in write mode a touch drag writes a stroke and does not pan or zoom the page; outside
//! write mode the pan and pinch of STORY-0265 still apply; a second finger ends the stroke and adds no
//! point; each stroke records the kind of pointer that drew it (DEC-0007). The input is injected as
//! egui events into the real frame, as in `pdf_touch.rs`.

mod common;
mod pdf_frame_common;

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase,
};
use pdf_frame_common::{Frames, frame_of, open_big, painted, run, send, settle, view};
use studyfrog_config::pdf_ink_pointer::PointerKind;
use studyfrog_ui::pdf_types::{PdfMsg, Zoom};
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};

/// A point on the visible part of the page at 200 % (the page is taller than the 800 pt window, and
/// egui does not hit-test outside the window, so the gestures start here).
const VISIBLE: Pos2 = Pos2::new(600.0, 450.0);

/// One finger event as eframe's winit integration delivers it: the `Touch` event for every finger,
/// and for the first finger also the pointer events it emulates (move, press, release).
fn touch(id: u64, phase: TouchPhase, pos: Pos2) -> Vec<Event> {
    let mut out = vec![Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(id),
        phase,
        pos,
        force: None,
    }];
    if id != 1 {
        return out;
    }
    let press = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    match phase {
        TouchPhase::Start => out.extend([Event::PointerMoved(pos), press(true)]),
        TouchPhase::Move => out.push(Event::PointerMoved(pos)),
        TouchPhase::End | TouchPhase::Cancel => out.extend([press(false), Event::PointerGone]),
    }
    out
}

/// A mouse drag as eframe delivers it: move, press, move, release.
fn mouse(at: &[Pos2], press: bool) -> Vec<Vec<Event>> {
    let mut frames = Vec::new();
    for (i, p) in at.iter().enumerate() {
        let mut ev = vec![Event::PointerMoved(*p)];
        if i == 0 && press {
            ev.push(Event::PointerButton {
                pos: *p,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            });
        }
        frames.push(ev);
    }
    let last = *at.last().unwrap();
    frames.push(vec![Event::PointerButton {
        pos: last,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    frames
}

/// The first touch switches on the touch layout (DEC-0008), which moves the page once. A test does
/// this before it measures the page, so the gesture starts on the layout it stays in.
fn prime_touch_layout(f: &mut Frames) {
    for phase in [TouchPhase::Start, TouchPhase::End] {
        let events = vec![Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos: Pos2::new(1190.0, 790.0),
            force: None,
        }];
        let fx = frame_of(f, events);
        run(f, fx);
    }
}

/// The rectangle of the page being read, as painted once the pictures have arrived.
fn page_rect(f: &mut Frames) -> egui::Rect {
    let first = frame_of(f, Vec::new());
    settle(f, first);
    let (_, pictures) = painted(f);
    pictures
        .into_iter()
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        .expect("a page picture is painted")
        .rect
}

/// Runs one frame per entry of `frames` (delivering what each asks for), then settles.
fn play(f: &mut Frames, frames: Vec<Vec<Event>>) {
    for events in frames {
        let fx = frame_of(f, events);
        run(f, fx);
    }
    let first = frame_of(f, Vec::new());
    settle(f, first);
}

/// Opens the big PDF at 200 % in write mode, with the touch layout on.
fn writing(label: &str) -> Frames {
    let mut f = open_big(label);
    prime_touch_layout(&mut f);
    send(&mut f, PdfMsg::SetZoom(Zoom::Percent(200)));
    send(&mut f, PdfMsg::Ink(InkMsg::SetMode(InkMode::Write)));
    assert_eq!(view(&f).ink_mode, InkMode::Write);
    f
}

/// A one-finger drag across the page: down at `start`, then through `via` to `end`, then up.
fn finger_drag(id: u64, start: Pos2, via: &[Pos2]) -> Vec<Vec<Event>> {
    let mut frames = vec![touch(id, TouchPhase::Start, start)];
    frames.extend(via.iter().map(|p| touch(id, TouchPhase::Move, *p)));
    frames.push(touch(id, TouchPhase::End, *via.last().unwrap_or(&start)));
    frames
}

#[test]
fn touch_drag_in_write_mode_strokes_and_does_not_pan_or_zoom() {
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
fn touch_stroke_records_the_touch_pointer_type() {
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
fn mouse_stroke_records_the_mouse_pointer_type() {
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
fn a_second_finger_ends_the_stroke_and_adds_no_point() {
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
