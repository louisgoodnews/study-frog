//! Diary messages that change the diary state in place. The prompt messages call their own module by value and are
//! handled in `diary_ui.rs`.

use studyfrog_core::civil::add_months;

use crate::diary_msg::DiaryMsg;
use crate::diary_types::{DiaryEffect, draft_from_entry, new_draft};
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

/// Applies one diary message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: DiaryMsg) -> Vec<Effect> {
    match msg {
        DiaryMsg::SelectDate(date) => {
            state.diary.selected_date = date;
            Vec::new()
        }
        DiaryMsg::StepMonth(by) => {
            if let Some(next) = add_months(state.diary.selected_date, i64::from(by)) {
                state.diary.selected_date = next;
            }
            Vec::new()
        }
        DiaryMsg::SetViewMode(mode) => {
            state.diary.view_mode = mode;
            Vec::new()
        }
        DiaryMsg::SetFilterStack(stack) => {
            state.diary.filter_stack = stack;
            Vec::new()
        }
        DiaryMsg::SetFilterRating(scale, min) => {
            state.diary.filter_rating_scale = scale;
            state.diary.filter_min_rating = min;
            Vec::new()
        }
        DiaryMsg::SetSearch(query) => {
            state.diary.search_query = query;
            Vec::new()
        }
        DiaryMsg::NewEntry(date) => {
            state.diary.selected_date = date;
            state.diary.active_entry = Some(new_draft(date));
            Vec::new()
        }
        DiaryMsg::EditEntry(uid) => {
            if let Some(entry) = state.diary.entries.iter().find(|e| e.uid == uid) {
                state.diary.selected_date = entry.date;
                state.diary.active_entry = Some(draft_from_entry(entry));
            }
            Vec::new()
        }
        DiaryMsg::CloseEditor => {
            state.diary.active_entry = None;
            state.diary.delete_pending = None;
            Vec::new()
        }
        DiaryMsg::AskDeleteEntry(uid) => {
            state.diary.delete_pending = Some(uid);
            Vec::new()
        }
        DiaryMsg::KeepEntry => {
            state.diary.delete_pending = None;
            Vec::new()
        }
        DiaryMsg::SaveDraft => match state.diary.active_entry.take() {
            Some(draft) => vec![Effect::Diary(DiaryEffect::SaveEntry(Box::new(draft)))],
            None => Vec::new(),
        },
        DiaryMsg::DeleteEntry(uid) => {
            state.diary.delete_pending = None;
            if state
                .diary
                .active_entry
                .as_ref()
                .and_then(|d| d.uid)
                .is_some_and(|u| u == uid)
            {
                state.diary.active_entry = None;
            }
            vec![Effect::Diary(DiaryEffect::DeleteEntry(uid))]
        }
        DiaryMsg::EntriesLoaded(entries) => {
            state.diary.entries = entries;
            Vec::new()
        }
        DiaryMsg::DismissHomeHint => {
            state.diary.hint_dismissed = true;
            Vec::new()
        }
        DiaryMsg::Saved(Ok(text)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text,
            });
            Vec::new()
        }
        DiaryMsg::Saved(Err(text)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text,
            });
            Vec::new()
        }
        msg => {
            crate::diary_settings_apply::apply_settings(state, msg);
            Vec::new()
        }
    }
}
