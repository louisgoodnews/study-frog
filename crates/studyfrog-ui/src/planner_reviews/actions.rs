//! The planned reviews' actions: notices, confirming a typed date, a finished move and opening a stack.

use studyfrog_core::civil::{date_to_days, parse_date};
use studyfrog_core::uid::Uid;
use studyfrog_service::review_plan::Moved;

use super::load::reload;
use super::move_to::move_to;
use crate::effect::Effect;
use crate::model::ui_language::{label, label_args, label_count_args};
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
            let msg = label(&state.lang, "calendar-reviews-bad-date").into_owned();
            notice(state, NoticeKind::Error, msg);
            Vec::new()
        }
    }
}

/// Record a finished move: notify, keep the undo, mark the library stale and reload the reviews.
pub(super) fn moved(state: &mut State, result: Result<Box<Moved>, String>) -> Vec<Effect> {
    state.planner.moving = None;
    match result {
        Ok(m) => {
            let base = label_count_args(&state.lang, "calendar-reviews-moved", "n", m.moved, &[]);
            let text = match m.warning.as_deref() {
                Some(warning) => label_args(
                    &state.lang,
                    "calendar-reviews-moved-warn",
                    &[("base", &base), ("warning", warning)],
                ),
                None => base,
            };
            notice(state, NoticeKind::Info, text);
            state.planner.undo = (!m.undo.is_empty()).then_some(m.undo);
            state.library.stale = true;
            reload(state)
        }
        Err(e) => {
            let msg = label_args(
                &state.lang,
                "calendar-reviews-move-failed",
                &[("error", &e)],
            );
            notice(state, NoticeKind::Error, msg);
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
