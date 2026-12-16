//! Applies one math-drill message to the drill and returns the drill as it now stands. Pure.

use super::verify::check;
use super::{MathDrill, MathMsg, STEP_LABELS, new_drill};

/// Applies a message to the drill: edits a row or the answer, moves the keypad, reveals a hint or
/// shows the solution. Editing clears the feedback, and `Next` starts a new exercise from the seed.
pub(super) fn apply(d: MathDrill, msg: MathMsg) -> MathDrill {
    match msg {
        MathMsg::Step(i, text) => {
            let mut d = d;
            if let Some(slot) = d.steps.get_mut(i) {
                *slot = text;
            }
            MathDrill {
                feedback: None,
                ..d
            }
        }
        MathMsg::Answer(text) => MathDrill {
            answer: text,
            feedback: None,
            ..d
        },
        MathMsg::Active(i) => MathDrill {
            active: i.min(2),
            ..d
        },
        MathMsg::Key(key) => key_into(d, &key),
        MathMsg::Check => check(d),
        MathMsg::Solution => MathDrill {
            solution: !d.solution,
            ..d
        },
        MathMsg::Hint => MathDrill {
            hints: (d.hints + 1).min(STEP_LABELS.len()),
            ..d
        },
        MathMsg::Next => new_drill(d.seed.wrapping_add(1)),
        MathMsg::Open | MathMsg::Close => d,
    }
}

/// The keypad: digits and the decimal point go into the active row; `Del` deletes; `C` clears it.
fn key_into(d: MathDrill, key: &str) -> MathDrill {
    let mut d = d;
    let i = d.active;
    let row = &mut d.steps[i];
    match key {
        "Del" => {
            row.pop();
        }
        "C" => row.clear(),
        "-" => row.insert(0, '-'),
        k => row.push_str(k),
    }
    d.feedback = None;
    d
}
