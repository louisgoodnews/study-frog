//! Lifecycle events (ADR 0013): what happened in an instance, derived from the messages it applies and
//! from a probe of the state before and after. Pure; publishing is in `control_events`.

mod change;
mod from_msg;
mod types;

pub use change::from_change;
pub use from_msg::from_msg;
pub use types::{EVENT_KINDS, Lifecycle, Probe, probe};

use serde_json::{Value, json};

use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;

/// The lifecycle event of `kind` with its details.
fn event(kind: &'static str, data: Value) -> Lifecycle {
    Lifecycle { kind, data }
}

/// Apply `msg` to the model and add the events it caused to `out`; the effects it asks for.
pub fn apply_observed(model: &mut Model, msg: Msg, out: &mut Vec<Lifecycle>) -> Vec<Effect> {
    let before = probe(&model.state);
    out.extend(from_msg(&msg, &model.state));
    let effects = apply(model, msg);
    out.extend(from_change(&before, &model.state));
    effects
}

/// The event as the JSON a subscriber receives: kind, time and details.
pub fn event_json(ev: &Lifecycle, at_ms: i64) -> Value {
    json!({"kind": ev.kind, "at_ms": at_ms, "data": ev.data})
}
