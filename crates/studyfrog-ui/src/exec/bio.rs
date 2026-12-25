//! Execute bio recording and snapshot loading effects (`EPIC-078`, `STORY-0253`).

use studyfrog_core::bio::BioKind;
use studyfrog_core::time::UnixMs;
use studyfrog_service::bio::{NewBioEvent, delete_bio_event, load_bio_snapshot, record_bio_event};
use studyfrog_service::create::fresh_id_source;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::bio::{BioMsg, BioSnapshotRef};

/// Load [`BioSnapshot`] on the background worker.
pub fn load(w: &Worker, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let res = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => load_bio_snapshot(s, now)
            .map(BioSnapshotRef)
            .map_err(|e| e.to_string()),
    };
    Msg::Bio(BioMsg::Loaded(res))
}

/// Record a quick bio event on the background worker.
pub fn log_quick(
    w: &Worker,
    kind: BioKind,
    ago_minutes: u32,
    duration_min: Option<u32>,
    label: Option<String>,
    now_ns: i64,
) -> Msg {
    let now_ms = now_ns / 1_000_000;
    let at_ms = now_ms - i64::from(ago_minutes) * 60_000;
    let end_ms = duration_min.map(|d| UnixMs(at_ms + i64::from(d) * 60_000));
    let res = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => fresh_id_source(u64::try_from(now_ms).unwrap_or(0))
            .and_then(|ids| {
                record_bio_event(
                    s,
                    NewBioEvent {
                        kind,
                        at_ms: UnixMs(at_ms),
                        end_ms,
                        label,
                        amount: duration_min.map(|d| format!("{:.1} h", f64::from(d) / 60.0)),
                        note: None,
                    },
                    ids,
                )
            })
            .map_err(|e| e.to_string()),
    };
    Msg::Bio(BioMsg::Recorded(res))
}

/// Delete a bio event on the background worker.
pub fn delete(w: &Worker, uid: String) -> Msg {
    let res = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => delete_bio_event(s, &uid)
            .map(|_| uid)
            .map_err(|e| e.to_string()),
    };
    Msg::Bio(BioMsg::Deleted(res))
}
