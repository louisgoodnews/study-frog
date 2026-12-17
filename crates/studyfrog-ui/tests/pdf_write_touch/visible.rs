use super::*;

/// A point on the visible part of the page at 200 % (the page is taller than the 800 pt window, and
/// egui does not hit-test outside the window, so the gestures start here).
pub(super) const VISIBLE: Pos2 = Pos2::new(600.0, 450.0);

/// One finger event as eframe's winit integration delivers it: the `Touch` event for every finger,
/// and for the first finger also the pointer events it emulates (move, press, release).
pub(super) fn touch(id: u64, phase: TouchPhase, pos: Pos2) -> Vec<Event> {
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
pub(super) fn mouse(at: &[Pos2], press: bool) -> Vec<Vec<Event>> {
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
pub(super) fn prime_touch_layout(f: &mut Frames) {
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
pub(super) fn page_rect(f: &mut Frames) -> egui::Rect {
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
pub(super) fn play(f: &mut Frames, frames: Vec<Vec<Event>>) {
    for events in frames {
        let fx = frame_of(f, events);
        run(f, fx);
    }
    let first = frame_of(f, Vec::new());
    settle(f, first);
}

/// Opens the big PDF at 200 % in write mode, with the touch layout on.
pub(super) fn writing(label: &str) -> Frames {
    let mut f = open_big(label);
    prime_touch_layout(&mut f);
    send(&mut f, PdfMsg::SetZoom(Zoom::Percent(200)));
    send(&mut f, PdfMsg::Ink(InkMsg::SetMode(InkMode::Write)));
    assert_eq!(view(&f).ink_mode, InkMode::Write);
    f
}

/// A one-finger drag across the page: down at `start`, then through `via` to `end`, then up.
pub(super) fn finger_drag(id: u64, start: Pos2, via: &[Pos2]) -> Vec<Vec<Event>> {
    let mut frames = vec![touch(id, TouchPhase::Start, start)];
    frames.extend(via.iter().map(|p| touch(id, TouchPhase::Move, *p)));
    frames.push(touch(id, TouchPhase::End, *via.last().unwrap_or(&start)));
    frames
}
