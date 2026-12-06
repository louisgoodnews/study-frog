//! Storing notifications: the record form and the text kept for a click target.

use studyfrog_md::ulid::{format_ulid, parse_ulid};
use studyfrog_store::notifications::StoredNotification;

use super::{Notification, NotifyTarget};
use crate::state::{NoticeKind, Screen};

/// The screens a notification can open, with the keys stored for them.
const SCREENS: [(Screen, &str); 7] = [
    (Screen::Home, "home"),
    (Screen::Library, "library"),
    (Screen::Calendar, "calendar"),
    (Screen::Board, "board"),
    (Screen::Reports, "reports"),
    (Screen::Settings, "settings"),
    (Screen::Rehearse, "rehearse"),
];

/// The text stored for a target.
pub fn target_text(t: &NotifyTarget) -> Option<String> {
    match t {
        NotifyTarget::Item(uid) => Some(format!("item:{}", format_ulid(*uid))),
        NotifyTarget::Screen(s) => SCREENS
            .iter()
            .find(|(x, _)| x == s)
            .map(|(_, k)| format!("screen:{k}")),
    }
}

/// The target a stored key names, if it is still known.
fn target_from(text: &str) -> Option<NotifyTarget> {
    if let Some(id) = text.strip_prefix("item:") {
        return parse_ulid(id).map(NotifyTarget::Item);
    }
    let key = text.strip_prefix("screen:")?;
    SCREENS
        .iter()
        .find(|(_, k)| *k == key)
        .map(|(s, _)| NotifyTarget::Screen(*s))
}

/// The record to store.
pub fn to_stored(n: &Notification) -> StoredNotification {
    StoredNotification {
        id: n.id as i64,
        kind: if n.kind == NoticeKind::Error {
            "error"
        } else {
            "info"
        }
        .to_owned(),
        text: n.text.clone(),
        at_ms: n.at_ms,
        read: n.read,
        target: n.target.as_ref().and_then(target_text),
    }
}

/// The notification for a stored record.
pub fn from_stored(s: StoredNotification) -> Notification {
    Notification {
        id: s.id.max(0) as u64,
        kind: if s.kind == "error" {
            NoticeKind::Error
        } else {
            NoticeKind::Info
        },
        text: s.text,
        at_ms: s.at_ms,
        read: s.read,
        target: s.target.as_deref().and_then(target_from),
    }
}
