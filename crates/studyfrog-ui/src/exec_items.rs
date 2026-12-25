//! Performing the item-list effects of the stack browser. Thin: the queries live in the store.
use crate::msg::MsgBrowse;

use studyfrog_store::overview::{list_items, status_counts};

use studyfrog_core::plan::ItemKind;
use studyfrog_service::content::load_item_content;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::memory::MemoryMsg;
use crate::state::Selection;

/// The items directly in the selected stack (or the inbox).
pub fn items(w: &Worker, selection: &Selection) -> Msg {
    let folder = match selection {
        Selection::Stack(f) => Some(f.as_str()),
        Selection::Inbox | Selection::Nothing => None,
    };
    match &w.session {
        Some(s) => Msg::Browse(MsgBrowse::ItemsLoaded(
            list_items(&s.conn, folder).map_err(|e| e.to_string()),
        )),
        None => Msg::Browse(MsgBrowse::ItemsLoaded(Ok(Vec::new()))),
    }
}

/// How many items of the selected stack and its sub-stacks are in each status.
pub fn counts(w: &Worker, selection: &Selection) -> Msg {
    let (Selection::Stack(folder), Some(s)) = (selection, &w.session) else {
        return Msg::Browse(MsgBrowse::StatusCountsLoaded(Ok(Vec::new())));
    };
    Msg::Browse(MsgBrowse::StatusCountsLoaded(
        status_counts(&s.conn, folder).map_err(|e| e.to_string()),
    ))
}

/// Store a recorded view. A failure is not shown: losing a few seconds of timing must not interrupt the user.
pub fn record_view(w: &Worker, v: crate::view_time::ViewRecord, now_ns: i64) -> Vec<Msg> {
    let crate::view_time::ViewRecord {
        item,
        kind,
        active_ms,
        expected_ms,
    } = v;
    if let Some(s) = &w.session {
        let at = studyfrog_core::time::UnixMs(now_ns / 1_000_000);
        let _ = studyfrog_store::views::insert_view(
            &s.conn,
            &studyfrog_core::views::ViewEvent {
                item,
                kind,
                at,
                active_ms,
                expected_ms,
            },
        );
    }
    Vec::new()
}

/// Store a change to the notifications, or read the list. A failed write is not reported: the list on screen is right.
pub fn notifications(w: &Worker, op: crate::notify::NotifyEffect, now_ns: i64) -> Vec<Msg> {
    use crate::notify::{MAX_AGE_MS, MAX_NOTIFICATIONS, NotifyEffect};
    use crate::notify_types::{from_stored, to_stored};
    use studyfrog_store::notifications as db;
    if let NotifyEffect::Log(kind, text, at_ms) = op {
        crate::exec_log::log_notice(w, kind, text, at_ms);
        return Vec::new();
    }
    if op == NotifyEffect::OpenLogs {
        return crate::exec_log::open_logs(w);
    }
    let Some(s) = &w.session else {
        return Vec::new();
    };
    let c = &s.conn;
    let now_ms = now_ns / 1_000_000;
    let _ = match op {
        NotifyEffect::Load => {
            let list = db::load_notifications(c).map(|l| l.into_iter().map(from_stored).collect());
            let msg =
                crate::chrome::ChromeMsg::NotificationsLoaded(list.map_err(|e| e.to_string()));
            return vec![Msg::Chrome(msg)];
        }
        NotifyEffect::Add(n) => db::insert_notification(c, &to_stored(&n)),
        NotifyEffect::SetRead(id, read) => db::set_notification_read(c, id as i64, read),
        NotifyEffect::SetAllRead(read) => db::set_all_notifications_read(c, read),
        NotifyEffect::Delete(id) => db::delete_notification(c, id as i64),
        NotifyEffect::Clear => db::clear_notifications(c),
        NotifyEffect::Prune => db::prune_notifications(c, MAX_NOTIFICATIONS, now_ms - MAX_AGE_MS),
        NotifyEffect::Log(..) | NotifyEffect::OpenLogs => return Vec::new(),
    };
    Vec::new()
}

/// Every item of the vault as a row of the library list.
pub fn library(w: &Worker, now_ns: i64) -> Msg {
    use crate::library_ui::LibraryMsg;
    let rows = match &w.session {
        Some(s) => studyfrog_service::library_rows::load_library_rows(
            s,
            studyfrog_core::time::UnixMs(now_ns / 1_000_000),
        )
        .map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    };
    Msg::Library(LibraryMsg::Loaded(rows))
}

/// The most cards read from one stack; a game uses at most eight pairs of them.
const MAX_CANDIDATES: usize = 40;

/// The cards of the stack (or the inbox) that a memory game can use.
pub fn memory_deck(w: &Worker, folder: Option<String>) -> Msg {
    let result = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => read_cards(s, folder.as_deref()),
    };
    Msg::Memory(MemoryMsg::Loaded(result))
}

/// Reads the prompt and answer of the card items in a folder, or in every folder, up to the candidate limit.
fn read_cards(
    s: &studyfrog_service::session::VaultSession,
    folder: Option<&str>,
) -> Result<Vec<(String, String)>, String> {
    let rows = list_items(&s.conn, folder).map_err(|e| e.to_string())?;
    rows.iter()
        .filter(|row| row.kind == ItemKind::Card)
        .take(MAX_CANDIDATES)
        .map(|row| {
            load_item_content(s, row.uid)
                .map(|c| (c.prompt, c.answer))
                .map_err(|e| e.to_string())
        })
        .collect()
}
