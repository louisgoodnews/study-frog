//! Write mode and touch (STORY-0266, DEC-0007): the kind of pointer that presses, the fingers on the
//! screen, and whether a second finger has ended the stroke being drawn. The state lives in egui's
//! memory and is read once per frame, so the page view and the ink input agree on it.

use eframe::egui::{self, Event, TouchId, TouchPhase};
use studyfrog_config::pdf_ink_pointer::PointerKind;

/// The touch state between frames.
#[derive(Clone, Debug, Default)]
struct Fingers {
    /// Fingers on the screen, in the order they went down.
    down: Vec<TouchId>,
    /// A second finger went down this frame.
    second: bool,
    /// The kind of the latest press; `None` before any press.
    press: Option<PointerKind>,
    /// A second finger ended the stroke being drawn: its drag adds no more points.
    closed: bool,
}

/// A fixed key, so the state is the same from one frame to the next (`Id::unique` gives a new one each time).
#[allow(deprecated)] // `Id::new` is the only constructor that is fixed across calls and frames
fn key() -> egui::Id {
    egui::Id::new("pdf-write-touch")
}

/// Returns the touch fingers state stored in the context, or an empty state when none is stored.
fn load(ctx: &egui::Context) -> Fingers {
    ctx.data(|d| d.get_temp::<Fingers>(key()))
        .unwrap_or_default()
}

/// Stores the touch fingers state in the context.
fn store(ctx: &egui::Context, f: Fingers) {
    ctx.data_mut(|d| d.insert_temp(key(), f));
}

/// Read this frame's touch and press events. Call once per frame, before the page is drawn.
pub fn observe(ctx: &egui::Context) {
    let events = ctx.input(|i| i.events.clone());
    let mut f = load(ctx);
    f.second = false;
    let mut touched = false;
    for e in &events {
        if let Event::Touch { id, phase, .. } = e {
            touched = true;
            track(&mut f, *id, *phase);
        }
    }
    // A press that comes with a touch event (or while a finger is down) is a touch; any other is a mouse.
    for e in &events {
        if let Event::PointerButton { pressed: true, .. } = e {
            let finger = touched || !f.down.is_empty();
            f.press = Some(if finger {
                PointerKind::Touch
            } else {
                PointerKind::Mouse
            });
        }
    }
    store(ctx, f);
}

/// Updates the touch fingers state for one touch phase: it adds or removes the finger and notes when a second one is down.
fn track(f: &mut Fingers, id: TouchId, phase: TouchPhase) {
    match phase {
        TouchPhase::Start => {
            if !f.down.contains(&id) {
                f.down.push(id);
                f.second |= f.down.len() >= 2;
            }
        }
        TouchPhase::End | TouchPhase::Cancel => f.down.retain(|d| *d != id),
        TouchPhase::Move => {}
    }
}

/// The kind of pointer that made the latest press, a mouse when none has been seen.
pub fn press_kind(ctx: &egui::Context) -> PointerKind {
    load(ctx).press.unwrap_or(PointerKind::Mouse)
}

/// Whether a second finger went down this frame.
pub fn second_finger(ctx: &egui::Context) -> bool {
    load(ctx).second
}

/// Whether the stroke being drawn was ended by a second finger.
pub fn closed(ctx: &egui::Context) -> bool {
    load(ctx).closed
}

/// Mark the stroke being drawn as ended (`true`), or open it again for the next drag (`false`).
pub fn set_closed(ctx: &egui::Context, closed: bool) {
    let mut f = load(ctx);
    f.closed = closed;
    store(ctx, f);
}
