//! Changing the sessions of the planner: reading the day, saving, deleting and skipping sessions.
use studyfrog_calendar::session::Session;
use studyfrog_calendar::timetable::timetable_to_session;
use studyfrog_core::civil::{Date, utc_to_local};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::planning::{
    cancel_occurrence, delete_session_checked, list_sessions, new_session_id, save_session_checked,
};
use studyfrog_service::session::{ServiceError, VaultSession};
use studyfrog_service::timezone::local_offset_minutes;

use super::ids;
use super::timetable::read_timetable;
use crate::exec::Worker;
use crate::msg::Msg;
use crate::planner::PlanMsg;

/// Today's date on the user's clock.
fn today(now_ns: i64) -> Date {
    let now = UnixMs(now_ns / 1_000_000);
    utc_to_local(now, local_offset_minutes(now)).date
}

/// Run a session change on the open vault and report the sessions it leaves.
fn run_sessions(
    w: &mut Worker,
    f: impl FnOnce(&mut VaultSession) -> Result<Vec<Session>, ServiceError>,
) -> Msg {
    let result = match &mut w.session {
        Some(s) => f(s).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::Plan(PlanMsg::Changed(result))
}

/// Read the sessions, today's date and the stored timetable. The timetable reaches the Timetable
/// view here too, so its lectures show after a restart without a save (BUG-0044).
pub fn load_sessions(w: &mut Worker, now_ns: i64) -> Vec<Msg> {
    let Some(s) = &w.session else {
        return vec![Msg::Plan(PlanMsg::Loaded(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))))];
    };
    let d = today(now_ns);
    let timetable = read_timetable(s);
    let sessions = list_sessions(s).map_err(|e| e.to_string()).map(|mut all| {
        all.extend(
            timetable
                .iter()
                .flatten()
                .map(|entry| timetable_to_session(entry, d)),
        );
        (all, d)
    });
    vec![
        Msg::Plan(PlanMsg::Loaded(sessions)),
        Msg::Plan(PlanMsg::TimetableLoaded(timetable)),
    ]
}

/// Store a session, giving a new one its id first.
pub fn save(w: &mut Worker, s: Session, now_ns: i64) -> Msg {
    run_sessions(w, |session| {
        let id = if s.id == Uid(0) {
            new_session_id(ids(now_ns)?)
        } else {
            s.id
        };
        save_session_checked(session, Session { id, ..s })
    })
}

/// Delete a session.
pub fn delete(w: &mut Worker, id: Uid) -> Msg {
    run_sessions(w, |session| delete_session_checked(session, id))
}

/// Skip one occurrence.
pub fn skip(w: &mut Worker, id: Uid, date: Date) -> Msg {
    run_sessions(w, |session| cancel_occurrence(session, id, date))
}
