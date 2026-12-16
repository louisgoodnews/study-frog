//! The home summary: computes every figure of the home screen at one moment, from the index and the schedule.

use std::collections::{BTreeSet, HashMap};

use studyfrog_achieve::stats::streak_days;
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_core::civil::utc_to_local;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::queue::build::build_queue;
use studyfrog_rehearsal::queue::candidate::{Budgets, budget_unlimited};
use studyfrog_store::achievements::load_review_rows;
use studyfrog_store::home::{count_reviews_between, recent_runs};
use studyfrog_store::overview::{load_indexed_items, load_overview, recent_items};
use studyfrog_store::schedule_stacks::load_stack_schedules;
use studyfrog_store::stack_scope::stack_homes;

use super::helpers::{kept_due_items, upcoming};
use super::types::{HomeSummary, StackDue, TodaySession};
use crate::attention::needs_attention;
use crate::day::DayWindow;
use crate::expiry::{expired_stacks, today_of, without_expired};
use crate::planning::list_sessions;
use crate::queue::{candidates, stack_budgets};
use crate::session::{ServiceError, VaultSession, current_settings};
use crate::settings::{params_for, scheduler_for};

/// Milliseconds in one day, used to turn Unix times into local days.
const MS_PER_DAY: i64 = 86_400_000;

/// Compute the summary at `now`; `offset_minutes` is the local UTC offset and `day` the local day.
pub fn home_summary(
    session: &VaultSession,
    now: UnixMs,
    offset_minutes: i32,
    day: DayWindow,
) -> Result<HomeSummary, ServiceError> {
    let store = ServiceError::Store;
    let conn = &session.conn;
    let vault = current_settings(session);
    let homes = stack_homes(conn).map_err(store)?;
    let sched = load_stack_schedules(conn, |stack| scheduler_for(&vault, homes.get(&stack)))
        .map_err(store)?;
    let expired = expired_stacks(conn, today_of(day)).map_err(store)?;
    let items = without_expired(load_indexed_items(conn).map_err(store)?, &expired);
    let overview = load_overview(conn).map_err(ServiceError::Store)?;
    let due_cutoff = UnixMs(now.0.max(day.end.0.saturating_sub(1)));

    let cands = candidates(&items, (&sched, &[]), &HashMap::new());
    let mut per: HashMap<Uid, (usize, usize)> = HashMap::new();
    for it in &items {
        for stack in std::iter::once(it.stack).chain(it.also_in.iter().copied()) {
            let e = per.entry(stack).or_default();
            match sched.get(&(it.uid, stack)).map(|s| s.due) {
                Some(due) if due <= due_cutoff => e.0 += 1,
                None => e.1 += 1,
                Some(_) => {}
            }
        }
    }
    let stacks: Vec<StackDue> = overview
        .stacks
        .iter()
        .map(|s| {
            let (due, new) = per.get(&s.uid).copied().unwrap_or_default();
            StackDue {
                uid: s.uid,
                folder: s.folder.clone(),
                title: s.title.clone(),
                due,
                new,
            }
        })
        .collect();
    let budgets = Budgets {
        global: budget_unlimited(),
        per_stack: stack_budgets(conn, day).map_err(ServiceError::Store)?,
    };
    let ready = build_queue(
        &cands,
        &plan_spaced(),
        due_cutoff,
        &budgets,
        &params_for(&vault, None),
    )
    .len();

    let local_now = utc_to_local(now, offset_minutes);
    let days: BTreeSet<i64> = load_review_rows(conn)
        .map_err(ServiceError::Store)?
        .iter()
        .map(|r| (r.at_ms + i64::from(offset_minutes) * 60_000).div_euclid(MS_PER_DAY))
        .collect();
    let today_index = (now.0 + i64::from(offset_minutes) * 60_000).div_euclid(MS_PER_DAY);
    let sessions = list_sessions(session)?;
    let title_of = |uid: Uid| {
        overview
            .stacks
            .iter()
            .find(|s| s.uid == uid)
            .map(|s| s.title.clone())
    };
    let sessions_today = occurrences_all(&sessions, local_now.date, local_now.date)
        .into_iter()
        .filter_map(|o| {
            let s = sessions.iter().find(|s| s.id == o.session)?;
            Some(TodaySession {
                title: s.title.clone(),
                start_minute: o.start_minute,
                duration_min: o.duration_min,
                stack: s.stack.and_then(title_of),
            })
        })
        .collect();
    Ok(HomeSummary {
        now_ms: now.0,
        today: local_now.date,
        hour: (local_now.minute / 60) as u8,
        ready_today: ready,
        due_now: stacks.iter().map(|s| s.due).sum(),
        new_items: stacks.iter().map(|s| s.new).sum(),
        reviews_today: count_reviews_between(conn, day.start.0, day.end.0)
            .map_err(ServiceError::Store)?,
        streak_days: streak_days(&days, today_index),
        stacks,
        recent_items: recent_items(conn, 6).map_err(ServiceError::Store)?,
        recent_runs: recent_runs(conn, 5).map_err(ServiceError::Store)?,
        sessions_today,
        due_items: kept_due_items(conn, due_cutoff, &items)?,
        upcoming: upcoming(&sessions, local_now.date),
        attention: needs_attention(conn, &items, now).map_err(store)?,
    })
}
