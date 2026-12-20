//! Performing the trash section's effects (STORY-0327). Thin: the rules live in the service.

use studyfrog_core::time::UnixMs;
use studyfrog_md::rfc3339::format_rfc3339;
use studyfrog_service::session::{ServiceError, VaultSession, vault_info};
use studyfrog_service::trash::{TrashEntry, days_left};
use studyfrog_service::trash_expiry::{delete_entry, empty_trash, list_trash};
use studyfrog_service::trash_restore::restore_entry;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::trash_ui::{TrashEffect, TrashMsg, TrashRow};

/// The error text used when a trash action runs while no vault is open.
const NO_VAULT: &str = "no vault is open";

/// The display row of one entry, with the days left counted at `now` (milliseconds).
fn row(entry: &TrashEntry, now: u64) -> TrashRow {
    let paths: Vec<&str> = entry.parts.iter().map(|p| p.original.as_str()).collect();
    let deleted = format_rfc3339(UnixMs(entry.deleted_ms as i64))
        .map_or_else(String::new, |t| t.chars().take(10).collect());
    TrashRow {
        id: entry.id.clone(),
        paths: paths.join(", "),
        deleted,
        days_left: days_left(entry.deleted_ms, now),
    }
}

/// Reads the trash of the open vault and reports its rows.
fn listed(w: &Worker, now_ns: i64) -> Msg {
    let now = u64::try_from(now_ns / 1_000_000).unwrap_or(0);
    let result = match &w.session {
        Some(s) => list_trash(&s.root)
            .map(|entries| {
                entries
                    .iter()
                    .map(|e| row(e, now))
                    .collect::<Vec<TrashRow>>()
            })
            .map_err(|e| e.to_string()),
        None => Err(NO_VAULT.to_owned()),
    };
    Msg::Trash(TrashMsg::Listed(result))
}

/// Runs one change on the open vault and reports the vault after it.
fn changed(
    w: &mut Worker,
    change: impl FnOnce(&mut VaultSession) -> Result<(), ServiceError>,
) -> Msg {
    let result = match w.session.as_mut() {
        Some(s) => change(s)
            .and_then(|()| vault_info(&s.root, &s.conn))
            .map(Box::new)
            .map_err(|e| e.to_string()),
        None => Err(NO_VAULT.to_owned()),
    };
    Msg::Trash(TrashMsg::Changed(result))
}

/// Perform one trash effect and report the result as a message.
pub fn execute(w: &mut Worker, effect: TrashEffect, now_ns: i64) -> Vec<Msg> {
    let msg = match effect {
        TrashEffect::Load => listed(w, now_ns),
        TrashEffect::Restore(id) => changed(w, move |s| restore_entry(s, &id).map(|_| ())),
        TrashEffect::DeleteForever(id) => changed(w, move |s| delete_entry(&s.root, &id)),
        TrashEffect::Empty => changed(w, |s| empty_trash(&s.root).map(|_| ())),
    };
    vec![msg]
}
