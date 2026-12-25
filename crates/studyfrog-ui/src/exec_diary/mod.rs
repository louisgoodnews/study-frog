//! Performing the diary effects against the vault: loading, saving and deleting entries.
use std::fs;

use studyfrog_core::uid::Uid;
use studyfrog_store::diary::{list_all_diary_entries, load_diary_entry};
use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use crate::diary_msg::DiaryMsg;
use crate::diary_types::DiaryEffect;
use crate::exec::Worker;
use crate::msg::Msg;
use crate::view::help::tr;

mod draft;
mod save;

use save::save_entry;

/// Load every diary entry of the open vault for the list.
fn load_entries_msg(w: &Worker) -> Msg {
    let entries = match &w.session {
        Some(s) => list_all_diary_entries(&s.conn).unwrap_or_default(),
        None => Vec::new(),
    };
    Msg::Diary(DiaryMsg::EntriesLoaded(entries))
}

/// Delete a diary entry's file, reindex the vault and report the refreshed entries.
fn delete_entry(w: &mut Worker, uid: Uid) -> Vec<Msg> {
    let Some(session) = &mut w.session else {
        return Vec::new();
    };
    let entry_opt = load_diary_entry(&session.conn, uid).ok().flatten();
    if let Some(entry) = entry_opt {
        let file_path = session.root.join(&entry.path);
        let _ = fs::remove_file(file_path);
        let _ = reindex(&mut session.conn, &session.root);
        session.poll = prime(&session.root).unwrap_or_default();
    }
    let entries = list_all_diary_entries(&session.conn).unwrap_or_default();
    vec![
        Msg::Diary(DiaryMsg::EntriesLoaded(entries)),
        Msg::Diary(DiaryMsg::Saved(Ok(tr("diary-exec-deleted")))),
    ]
}

/// Execute a diary side effect.
pub fn execute(w: &mut Worker, effect: DiaryEffect, now_ns: i64) -> Vec<Msg> {
    match effect {
        DiaryEffect::LoadEntries => vec![load_entries_msg(w)],
        DiaryEffect::SaveEntry(draft) => save_entry(w, *draft, now_ns),
        DiaryEffect::DeleteEntry(uid) => delete_entry(w, uid),
    }
}
