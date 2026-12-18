//! The calendar's planned reviews: read from the schedule, and moved to another day without touching the memory state.

use std::collections::HashMap;

use studyfrog_calendar::review_plan::{PlanEntry, PlanItem, plan_entries};
use studyfrog_core::status::{effective_status, skips_schedule, status_from_name};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::due_dates::stack_statuses;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::overview::{StackRow, load_overview};
use studyfrog_store::schedule_stacks::load_stack_schedules;
use studyfrog_store::stack_scope::stack_homes;

use crate::session::{ServiceError, VaultSession};
use crate::timezone::local_day_of;

pub use self::moves::{Moved, Prior, move_reviews, undo_move};

mod moves;

/// Whether the stack at `folder` or one above it is done or paused.
fn stack_skips(statuses: &HashMap<String, Option<String>>, folder: &str) -> bool {
    let mut upto = String::new();
    folder.split('/').any(|part| {
        upto = if upto.is_empty() {
            part.to_owned()
        } else {
            format!("{upto}/{part}")
        };
        let stated = statuses.get(&upto).and_then(|s| s.as_deref());
        stated
            .and_then(status_from_name)
            .is_some_and(skips_schedule)
    })
}

/// The id of the stack whose folder matches the given folder, or None when there is none.
fn uid_of(stacks: &[StackRow], folder: Option<&String>) -> Option<Uid> {
    let folder = folder?;
    stacks.iter().find(|s| s.folder == *folder).map(|s| s.uid)
}

/// The planned reviews from `from_day` to `to_day` (local days counted from 1970-01-01).
pub fn plan_reviews(
    session: &VaultSession,
    days: (i64, i64),
) -> Result<Vec<PlanEntry>, ServiceError> {
    let conn = &session.conn;
    let store = ServiceError::Store;
    let stacks = load_overview(conn).map_err(store)?.stacks;
    let statuses = stack_statuses(conn).map_err(ServiceError::Store)?;
    let mut sizes: HashMap<Option<Uid>, usize> = HashMap::new();
    let mut planned = Vec::new();
    let vault = crate::session::current_settings(session);
    let homes = stack_homes(conn).map_err(store)?;
    let sched = load_stack_schedules(conn, |stack| {
        crate::settings::scheduler_for(&vault, homes.get(&stack))
    })
    .map_err(store)?;
    for (uid, meta) in load_item_meta(conn).map_err(store)? {
        let status = effective_status(meta.status.as_deref().and_then(status_from_name), true);
        let folders = meta.stack.iter().chain(meta.also_in.iter());
        for folder in folders
            .map(Some)
            .chain(meta.stack.is_none().then_some(None))
        {
            let stack = uid_of(&stacks, folder);
            *sizes.entry(stack).or_default() += 1;
            let Some(due) = sched.get(&(uid, stack.unwrap_or(Uid(0)))).map(|s| s.due.0) else {
                continue;
            };
            planned.push(PlanItem {
                uid,
                stack,
                due_day: local_day_of(UnixMs(due)),
                status,
                stack_skips: folder.is_some_and(|f| stack_skips(&statuses, f)),
            });
        }
    }
    Ok(plan_entries(&planned, &sizes, days))
}
