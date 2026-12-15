//! Whether a kind of bio event is due to be asked about again.

use super::*;

/// Return `true` if `kind` has not been logged within `cooldown_ms` before `now_ms`.
pub fn should_prompt_kind(
    events: &[BioEvent],
    kind: BioKind,
    now_ms: i64,
    cooldown_ms: i64,
) -> bool {
    let cutoff = now_ms - cooldown_ms.max(0);
    !events
        .iter()
        .any(|e| e.kind == kind && e.at_ms.0 >= cutoff && e.at_ms.0 <= now_ms)
}
