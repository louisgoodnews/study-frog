//! Execution of classroom effects (TASK-0293). Each effect calls one service use case on the worker
//! thread, so a slow local model never blocks the window. The result is the session as stored now.
//!
//! `effects` picks the use case for each effect; `turns` runs the model turns and stores answers.

mod effects;
mod turns;

use studyfrog_core::classroom::ClassroomSession;
use studyfrog_core::uid::Uid;
use studyfrog_store::classroom_store::load_session;

use self::effects::perform;
use crate::classroom_types::{ClassroomEffect, ClassroomMsg};
use crate::exec::Worker;
use crate::msg::Msg;

/// Performs one classroom effect and reports the stored session and any failure.
pub fn run(w: &mut Worker, effect: ClassroomEffect, now_ns: i64) -> Msg {
    let effect = match effect {
        ClassroomEffect::Saved(saved) => return super::classroom_saved::run(w, saved),
        other => other,
    };
    let now_ms = (now_ns / 1_000_000).max(0);
    let (id, outcome) = perform(w, effect, now_ms);
    let session = id.and_then(|id| reload(w, id));
    Msg::Classroom(ClassroomMsg::Done {
        session,
        error: outcome.err(),
    })
}

/// Loads the stored session `id` again, or nothing when it cannot be read.
fn reload(w: &Worker, id: Uid) -> Option<ClassroomSession> {
    let vault = w.session.as_ref()?;
    load_session(&vault.conn, id).ok().flatten()
}

/// Converts a millisecond clock value to unsigned, clamping a negative one to zero.
fn now_ms_u64(now_ms: i64) -> u64 {
    u64::try_from(now_ms).unwrap_or(0)
}
