//! Timetable entries: reading the stored entries, and saving or deleting one.
use studyfrog_calendar::timetable::TimetableEntry;
use studyfrog_core::uid::Uid;
use studyfrog_service::session::VaultSession;

use super::ids;
use crate::exec::Worker;
use crate::msg::Msg;
use crate::planner::PlanMsg;

/// The stored timetable entries, as the Timetable view and the homework screen list them.
pub fn read_timetable(s: &VaultSession) -> Result<Vec<TimetableEntry>, String> {
    studyfrog_service::timetable::list_timetable_entries(s).map_err(|e| e.to_string())
}

/// Store a timetable entry, giving a new one an id first.
pub fn save_timetable(
    w: &mut Worker,
    entry: studyfrog_calendar::timetable::TimetableEntry,
    now_ns: i64,
) -> Msg {
    let result = match &mut w.session {
        Some(s) => {
            let id = if entry.id == Uid(0) {
                match ids(now_ns) {
                    Ok(source) => studyfrog_service::timetable::new_timetable_id(source),
                    Err(e) => return Msg::Plan(PlanMsg::TimetableChanged(Err(e.to_string()))),
                }
            } else {
                entry.id
            };
            studyfrog_service::timetable::save_timetable_entry_checked(
                s,
                studyfrog_calendar::timetable::TimetableEntry { id, ..entry },
            )
            .map_err(|e| e.to_string())
        }
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Plan(PlanMsg::TimetableChanged(result))
}

/// Delete a timetable entry.
pub fn delete_timetable(w: &mut Worker, id: Uid) -> Msg {
    let result = match &mut w.session {
        Some(s) => studyfrog_service::timetable::delete_timetable_entry_checked(s, id)
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Plan(PlanMsg::TimetableChanged(result))
}
