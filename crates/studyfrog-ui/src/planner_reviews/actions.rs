//! The planned reviews' actions: notices, confirming a typed date, a finished move and opening a stack.

use studyfrog_core::civil::{date_to_days, parse_date};
use studyfrog_core::uid::Uid;
use studyfrog_service::review_plan::Moved;

use super::load::reload;
use super::move_to::move_to;
use crate::effect::Effect;
use crate::msg::MsgBrowse;
use crate::state::{Notice, NoticeKind, Screen, Selection, State};

/// Set the notice the user sees, of the given kind and text.
pub(super) fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Move the entry to the date typed in the date field, or say the date is not valid.
pub(super) fn confirm(state: &mut State) -> Vec<Effect> {
    let Some(form) = state.planner.moving.clone() else {
        return Vec::new();
    };
    match parse_date(&form.text) {
        Some(date) => move_to(state, form.stack, form.day, date_to_days(date)),
        None => {
            notice(
                state,
                NoticeKind::Error,
                "Type the date as 2026-11-20.".to_owned(),
            );
            Vec::new()
        }
    }
}

/// Record a finished move: notify, keep the undo, mark the library stale and reload the reviews.
pub(super) fn moved(state: &mut State, result: Result<Box<Moved>, String>) -> Vec<Effect> {
    state.planner.moving = None;
    match result {
        Ok(m) => {
            let warn = m
                .warning
                .as_ref()
                .map_or(String::new(), |w| format!(" {w}"));
            let text = format!("Moved the reviews of {} item(s).{warn}", m.moved);
            notice(state, NoticeKind::Info, text);
            state.planner.undo = (!m.undo.is_empty()).then_some(m.undo);
            state.library.stale = true;
            reload(state)
        }
        Err(e) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not move the reviews: {e}"),
            );
            Vec::new()
        }
    }
}

/// Open the library on the stack of an entry, or on the inbox when the entry has none.
pub(super) fn open_stack(state: &mut State, stack: Option<Uid>) -> Vec<Effect> {
    let folder = state.vault.as_ref().and_then(|v| {
        v.overview
            .stacks
            .iter()
            .find(|s| Some(s.uid) == stack)
            .map(|s| s.folder.clone())
    });
    let selection = folder.map_or(Selection::Inbox, Selection::Stack);
    let mut effects = crate::nav::navigate_in_place(state, Screen::Library);
    effects.extend(crate::browse::apply(
        state,
        crate::msg::Msg::Browse(MsgBrowse::Select(selection)),
    ));
    effects
}
