//! Opening a notification: marks it read and shows the item it points to.

use super::apply;
use crate::chrome::Menu;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;
use crate::notify_types::{
    MAX_AGE_MS, MAX_NOTIFICATIONS, Notification, NotifyEffect, NotifyFilter, NotifyMsg,
    NotifyTarget, from_stored, target_text, to_stored,
};
use crate::state::State;

/// Opens a notification: marks it read, closes the menu and follows the notification's target.
pub(super) fn open(state: &mut State, id: u64) -> Vec<Effect> {
    let target = state
        .chrome
        .notifications
        .iter()
        .find(|n| n.id == id)
        .and_then(|n| n.target);
    let effects = apply(state, NotifyMsg::MarkRead(id, true));
    state.chrome.menu = state.chrome.menu.filter(|m| *m != Menu::Notifications);
    let follow = match target {
        Some(NotifyTarget::Screen(s)) => Some(Msg::Vault(MsgVault::Navigate(s))),
        Some(NotifyTarget::Item(uid)) => Some(Msg::Browse(MsgBrowse::OpenItem(uid))),
        None => None,
    };
    if let Some(msg) = follow {
        state.replay = Some(Box::new(msg));
    }
    effects
}
