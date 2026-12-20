//! Applying one validated input to the run: start, reveal, skip, and dispatch to the other transitions.

use studyfrog_core::event::{EventKind, Latency, LatencyKind};
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;

use crate::exam::is_exam;
use crate::input::{Action, Input, StepOutput};
use crate::session::{ItemPhase, Session, current_item};

use super::control::{abort, pause, resume};
use super::rate::rate;
use super::record::{event, item_latency};

/// Apply one validated input to the session and collect the events it produces.
pub(super) fn apply(s: &mut Session, input: Input) -> StepOutput {
    let t = input.t_ms;
    let mut out = StepOutput::default();
    let item = current_item(s);
    match input.action {
        Action::Start => start(s, t, &mut out),
        Action::Flip => reveal(
            s,
            t,
            item,
            LatencyKind::Flip,
            EventKind::ItemFlipped,
            &mut out,
        ),
        Action::SubmitAnswer(text) => {
            reveal(
                s,
                t,
                item,
                LatencyKind::Answer,
                EventKind::AnswerSubmitted(text),
                &mut out,
            );
            if is_exam(s) {
                // Locked: the exam moves on at once and the item never comes back.
                s.cursor += 1;
                show_next(s, t, &mut out);
            }
        }
        Action::Skip => skip(s, t, item, &mut out),
        Action::Rate(rating) => rate(s, t, item, rating, &mut out),
        Action::Mark(d) => out.events.push(event(s, t, item, EventKind::ItemMarked(d))),
        Action::Tick => {}
        Action::Convert(to) => super::convert::convert(s, to),
        Action::OpenHint => super::hint::open_hint(s, t, item, &mut out),
        Action::Pause => pause(s, t, &mut out),
        Action::Resume => resume(s, t, &mut out),
        Action::Abort => abort(s, t, &mut out),
    }
    out
}

/// Start the run and show its first item.
fn start(s: &mut Session, t: u32, out: &mut StepOutput) {
    s.run.state = RunState::Running;
    s.started_ms = t;
    out.events.push(event(s, t, None, EventKind::RunStarted));
    show_next(s, t, out);
}

/// Show the item at the cursor, or finish the run when the queue is exhausted.
pub(super) fn show_next(s: &mut Session, t: u32, out: &mut StepOutput) {
    match s.queue.get(s.cursor).copied() {
        Some(item) => {
            s.phase = ItemPhase::Shown;
            s.shown_at_ms = t;
            s.paused_in_item_ms = 0;
            s.hint_open = false;
            out.events
                .push(event(s, t, Some(item), EventKind::ItemShown));
        }
        None => {
            s.phase = ItemPhase::NoItem;
            s.run.state = RunState::Finished;
            out.events.push(event(s, t, None, EventKind::RunFinished));
        }
    }
}

/// Reveal the current item and record how long it was on screen as a `kind` latency.
fn reveal(
    s: &mut Session,
    t: u32,
    item: Option<Uid>,
    kind: LatencyKind,
    what: EventKind,
    out: &mut StepOutput,
) {
    s.phase = ItemPhase::Revealed;
    out.latency = item.map(|uid| Latency {
        item: uid,
        kind,
        ms: item_latency(s, t),
    });
    out.events.push(event(s, t, item, what));
}

/// Skip the current item, record the skip latency, and move the cursor on.
fn skip(s: &mut Session, t: u32, item: Option<Uid>, out: &mut StepOutput) {
    out.latency = item.map(|uid| Latency {
        item: uid,
        kind: LatencyKind::Skip,
        ms: item_latency(s, t),
    });
    out.events.push(event(s, t, item, EventKind::ItemSkipped));
    s.cursor += 1;
    show_next(s, t, out);
}
