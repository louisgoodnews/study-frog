//! Performing the homework screen's effects (STORY-0167). Thin: the rules live in the service.

use studyfrog_calendar::homework::HomeworkItem;
use studyfrog_core::civil::{LocalTime, utc_to_local};
use studyfrog_core::time::UnixMs;
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::homework::{
    advance_homework_status, delete_homework_checked, list_homework, new_homework_id,
    save_homework_checked, toggle_homework_step,
};
use studyfrog_service::session::{ServiceError, VaultSession};

use studyfrog_service::timezone::local_offset_minutes;

use crate::exec::Worker;
use crate::homework_msg::HomeworkMsg;
use crate::homework_msg::{HomeworkEffect, HomeworkResult};
use crate::msg::Msg;

/// The error text used when a homework action runs while no vault is open.
const NO_VAULT: &str = "no vault is open";

/// Converts a nanosecond timestamp into the local civil time.
fn clock(now_ns: i64) -> LocalTime {
    let now = UnixMs(now_ns / 1_000_000);
    utc_to_local(now, local_offset_minutes(now))
}

/// Run one change on the open vault and read the items back.
fn run(
    w: &mut Worker,
    clock: LocalTime,
    change: impl FnOnce(&mut VaultSession) -> Result<Vec<HomeworkItem>, ServiceError>,
) -> HomeworkResult {
    match &mut w.session {
        Some(s) => change(s)
            .map(|items| (items, clock))
            .map_err(|e| e.to_string()),
        None => Err(NO_VAULT.to_owned()),
    }
}

/// Saves a homework item in the open vault, keeping an existing id or giving a new item a fresh one.
fn save(
    w: &mut Worker,
    existing: Option<studyfrog_core::uid::Uid>,
    mut item: HomeworkItem,
    now_ns: i64,
) -> HomeworkResult {
    let clock = clock(now_ns);
    let id = match existing {
        Some(id) => id,
        None => {
            let ids = fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
                .map_err(|e| e.to_string())?;
            new_homework_id(ids)
        }
    };
    item.id = id;
    run(w, clock, |s| save_homework_checked(s, item))
}

/// Perform one homework effect and report the result as a message.
pub fn execute(w: &mut Worker, effect: HomeworkEffect, now_ns: i64) -> Msg {
    let clock = clock(now_ns);
    match effect {
        HomeworkEffect::Save { existing, item } => {
            Msg::Homework(HomeworkMsg::Saved(save(w, existing, item, now_ns)))
        }
        HomeworkEffect::Advance(id) => Msg::Homework(HomeworkMsg::Changed(run(w, clock, |s| {
            advance_homework_status(s, id)
        }))),
        HomeworkEffect::ToggleStep(id, index) => {
            Msg::Homework(HomeworkMsg::Changed(run(w, clock, |s| {
                toggle_homework_step(s, id, index)
            })))
        }
        HomeworkEffect::Delete(id) => Msg::Homework(HomeworkMsg::Deleted(run(w, clock, |s| {
            delete_homework_checked(s, id)
        }))),
    }
}

/// Read the homework items and the clock, for the calendar's deadline markers and the homework
/// screen, and the stored timetable beside them.
pub fn load(w: &crate::exec::Worker, now_ns: i64) -> Vec<crate::msg::Msg> {
    let now = UnixMs(now_ns / 1_000_000);
    let clock = utc_to_local(now, local_offset_minutes(now));
    let (result, timetable) = match &w.session {
        Some(s) => (
            list_homework(s)
                .map(|items| (items, clock))
                .map_err(|e| e.to_string()),
            crate::exec_plan::read_timetable(s),
        ),
        None => (Ok((Vec::new(), clock)), Ok(Vec::new())),
    };
    vec![
        crate::msg::Msg::Plan(crate::plan_msg::PlanMsg::HomeworkLoaded(result)),
        crate::msg::Msg::Plan(crate::plan_msg::PlanMsg::TimetableLoaded(timetable)),
    ]
}
