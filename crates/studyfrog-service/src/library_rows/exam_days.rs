//! The exam or deadline that matters for each stack: its own, or one of a stack above it.

use std::collections::HashMap;

use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::date_to_days;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::overview::StackRow;
use studyfrog_store::sessions::load_sessions;

use crate::familiarity::pick_exam;

/// The exam or deadline that matters for each stack: its own or one above it.
pub(crate) fn exams(
    conn: &rusqlite::Connection,
    stacks: &[StackRow],
    today: i64,
) -> Result<HashMap<String, i64>, StoreError> {
    let mut direct: HashMap<Uid, Vec<i64>> = HashMap::new();
    for s in load_sessions(conn)? {
        if let (true, Some(stack)) = (
            matches!(s.kind, EventKind::Exam | EventKind::Deadline),
            s.stack,
        ) {
            direct
                .entry(stack)
                .or_default()
                .push(date_to_days(s.start.date));
        }
    }
    let mut out = HashMap::new();
    for stack in stacks {
        let days: Vec<i64> = stacks
            .iter()
            .filter(|a| {
                stack.folder == a.folder || stack.folder.starts_with(&format!("{}/", a.folder))
            })
            .flat_map(|a| direct.get(&a.uid).cloned().unwrap_or_default())
            .collect();
        if let Some(d) = pick_exam(&days, today) {
            out.insert(stack.folder.clone(), d);
        }
    }
    Ok(out)
}
