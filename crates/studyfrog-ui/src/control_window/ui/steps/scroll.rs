//! The pointer scroll of a widget command: find the widget a scroll points at, move the pointer to its middle,
//! and turn the wheel there, as a mouse would.

use eframe::egui;
use serde_json::{Value, json};

use crate::control_reply::ui::{Widget, pick, widgets};
use crate::control_window::tree::{self, Shared};
use crate::control_window::ui::{Next, UiPending};

/// Frames to wait after a scroll before the answer, so the scroll area has moved.
const SCROLL_FRAMES: u64 = 4;

/// Whether a widget's rectangle (left, top, right, bottom) shares a point with the window.
fn on_screen([x0, y0, x1, y1]: [f64; 4], view: egui::Rect) -> bool {
    x1 > f64::from(view.min.x)
        && x0 < f64::from(view.max.x)
        && y1 > f64::from(view.min.y)
        && y0 < f64::from(view.max.y)
}

/// The widget a scroll points at: the one labelled `label` (as `pick`), else the one whose value holds it. The rows
/// of a list are text runs without a label, so their text is the only name they have.
fn target(
    frame: &egui::accesskit::TreeUpdate,
    label: &str,
    view: egui::Rect,
) -> Result<Widget, String> {
    pick(frame, label).or_else(|why| {
        let want = label.trim().to_lowercase();
        let valued: Vec<Widget> = widgets(frame)
            .into_iter()
            .filter(|w| w.value.is_some())
            .collect();
        let exact: Vec<Widget> = valued
            .iter()
            .filter(|w| {
                w.value
                    .as_deref()
                    .is_some_and(|v| v.trim().to_lowercase() == want)
            })
            .cloned()
            .collect();
        let mut hits = if exact.is_empty() {
            valued
                .into_iter()
                .filter(|w| {
                    w.value
                        .as_deref()
                        .is_some_and(|v| v.to_lowercase().contains(&want))
                })
                .collect()
        } else {
            exact
        };
        // A row scrolled out of its area is still in the tree, so only the rows in the window count.
        hits.retain(|w| w.bounds.is_some_and(|b| on_screen(b, view)));
        // A label and its text run share one place on screen: that is one row, not two.
        hits.dedup_by(|a, b| a.bounds == b.bounds);
        match hits.len() {
            0 => Err(why),
            1 => Ok(hits.remove(0)),
            n => Err(format!("{n} widgets show {label}: give more of their text")),
        }
    })
}

/// The scroll: the pointer moves to the middle of the widget, then the wheel turns. The scroll area
/// under the pointer takes it, as it would from a mouse.
pub(super) fn scroll(
    tree: &Shared,
    ctx: &egui::Context,
    p: &mut UiPending,
    frame: &egui::accesskit::TreeUpdate,
    (label, points): (&str, i32),
    now: u64,
) -> Next {
    if let Some(done) = p.acted.take() {
        return Next::Done(Ok(done));
    }
    let w = match target(frame, label, ctx.content_rect()) {
        Ok(w) => w,
        Err(why) => return Next::Done(Err(why)),
    };
    let Some([x0, y0, x1, y1]) = w.bounds else {
        return Next::Done(Err(format!(
            "{} has no place in the window to point at",
            w.label
        )));
    };
    let at = egui::pos2(((x0 + x1) / 2.0) as f32, ((y0 + y1) / 2.0) as f32);
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        // A positive Y moves the content down, so a view scrolled down has a negative one.
        delta: egui::vec2(0.0, -(points as f32)),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    tree::queue_events(tree, vec![egui::Event::PointerMoved(at), wheel]);
    p.acted = Some(scroll_json(&w.label, points, at));
    p.after = now + SCROLL_FRAMES;
    Next::Wait
}

/// The scroll's answer: the widget's label, the points asked and where the pointer went.
fn scroll_json(label: &str, points: i32, at: egui::Pos2) -> Value {
    json!({"scrolled": {"label": label, "points": points, "at": [at.x, at.y]}})
}
