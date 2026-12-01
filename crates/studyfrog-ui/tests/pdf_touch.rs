#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0265: two fingers pinch the page about the point between them, and one finger drags it.
//! The touches are injected as `egui::Event::Touch` into the real frame (layout, input and
//! tessellation), and the page is measured on what it paints: its rectangle on screen.

mod common;
mod pdf_frame_common;

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, Vec2,
};
use pdf_frame_common::{Frames, frame_of, open_big, painted, run, send, settle, view};
use studyfrog_ui::pdf_types::{PdfMsg, Zoom};

/// One finger event as eframe's winit integration delivers it: the `Touch` event for every
/// finger, and for the first finger also the pointer events it emulates (move, press, release).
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

/// The first touch switches on the touch layout (DEC-0008), which makes the header taller and moves
/// the page once. A test does this before it measures the page, so the gesture starts on the layout
/// it stays in. One finger touches an empty corner, with no pointer press, so nothing else happens.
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

/// The fraction of the page at `at`, per axis: 0 at the left or top edge, 1 at the right or bottom.
fn fraction(rect: egui::Rect, at: Pos2) -> Vec2 {
    (at - rect.min) / rect.size()
}

#[test]
fn pinch_keeps_the_point_between_the_fingers_in_place() {
    let mut f = open_big("pinch-centre");
    prime_touch_layout(&mut f);
    send(&mut f, PdfMsg::SetZoom(Zoom::Percent(100)));
    let before = page_rect(&mut f);
    let mid = before.min + before.size() * egui::vec2(0.3, 0.4);
    let fingers = |gap: f32| (mid - egui::vec2(gap, 0.0), mid + egui::vec2(gap, 0.0));
    let (a, b) = fingers(60.0);
    let mut frames = vec![
        [
            touch(1, TouchPhase::Start, a),
            touch(2, TouchPhase::Start, b),
        ]
        .concat(),
    ];
    for step in 1..=8 {
        let (a, b) = fingers(60.0 + 20.0 * step as f32);
        frames.push([touch(1, TouchPhase::Move, a), touch(2, TouchPhase::Move, b)].concat());
    }
    frames.push([touch(1, TouchPhase::End, a), touch(2, TouchPhase::End, b)].concat());
    play(&mut f, frames);
    let after = page_rect(&mut f);
    let zoom = view(&f).zoom;
    assert!(
        matches!(zoom, Zoom::Percent(p) if p > 100 && p <= 400),
        "the pinch zoomed in: {zoom:?}"
    );
    let (was, now) = (fraction(before, mid), fraction(after, mid));
    assert!(
        (was - now).abs().max_elem() < 0.01,
        "the point between the fingers moved: {was:?} became {now:?}"
    );
    assert!(view(&f).selection.is_empty(), "a pinch selects no words");
}

#[test]
fn one_finger_drag_pans_the_page_without_selecting_words() {
    let mut f = open_big("finger-pan");
    prime_touch_layout(&mut f);
    send(&mut f, PdfMsg::SetZoom(Zoom::Percent(200)));
    let before = page_rect(&mut f);
    let start = before.min + before.size() * egui::vec2(0.3, 0.3);
    let end = start + egui::vec2(-80.0, -50.0);
    let frames = vec![
        touch(1, TouchPhase::Start, start),
        touch(1, TouchPhase::Move, start + egui::vec2(-40.0, -25.0)),
        touch(1, TouchPhase::Move, end),
        touch(1, TouchPhase::End, end),
    ];
    play(&mut f, frames);
    let after = page_rect(&mut f);
    let moved = after.min - before.min;
    assert!(
        (moved - egui::vec2(-80.0, -50.0)).abs().max_elem() < 1.0,
        "the page followed the finger: moved {moved:?}"
    );
    assert_eq!(view(&f).zoom, Zoom::Percent(200), "a drag does not zoom");
    assert!(
        view(&f).selection.is_empty(),
        "a finger drag selects no words"
    );
}
