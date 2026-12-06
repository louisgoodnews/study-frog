//! The JSON pieces of an undo entry: hex text for file bytes, and the stored schedule states.

use serde_json::Value;
use studyfrog_core::memory::{MemState, Sm2State};
use studyfrog_core::time::UnixMs;
use studyfrog_store::schedule::{StoredMem, StoredSm2};

/// The lower-case hex text of `bytes`.
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes of the hex text `text`; `None` when it is not whole hex pairs.
pub(super) fn unhex(text: &str) -> Option<Vec<u8>> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

/// The number at index `i` of a JSON array.
fn num(v: &Value, i: usize) -> Option<f64> {
    v.get(i).and_then(Value::as_f64)
}

/// The integer at index `i` of a JSON array.
fn int(v: &Value, i: usize) -> Option<i64> {
    v.get(i).and_then(Value::as_i64)
}

/// The FSRS memory state stored as `[stability, difficulty, due, last review]`.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn mem_of(v: &Value) -> Option<StoredMem> {
    Some(StoredMem {
        state: MemState {
            stability: num(v, 0)? as f32,
            difficulty: num(v, 1)? as f32,
        },
        due: UnixMs(int(v, 2)?),
        last_review: UnixMs(int(v, 3)?),
    })
}

/// The SM-2 state stored as `[ease, repetitions, interval days, due, last review]`.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn sm2_of(v: &Value) -> Option<StoredSm2> {
    Some(StoredSm2 {
        state: Sm2State {
            ease: num(v, 0)? as f32,
            repetitions: u32::try_from(int(v, 1)?).ok()?,
            interval_days: u32::try_from(int(v, 2)?).ok()?,
        },
        due: UnixMs(int(v, 3)?),
        last_review: UnixMs(int(v, 4)?),
    })
}
