//! Applying a bulk-library message: the selection, the bulk actions and their results.

use super::{BulkMsg, LibraryEffect, done, notice, open_filter, save_current, selected};
use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::state::{NoticeKind, State};
use studyfrog_service::bulk::BulkEdit;

/// Applies a message of the selection, the bulk bar or the saved filters to the state.
pub(crate) fn apply(state: &mut State, msg: BulkMsg) -> Vec<Effect> {
    match msg {
        BulkMsg::Select(uid, on) => {
            if on {
                state.library.selected.insert(uid);
            } else {
                state.library.selected.remove(&uid);
            }
            Vec::new()
        }
        BulkMsg::SelectAll(on) => {
            let lib = &mut state.library;
            lib.selected = if on {
                lib.shown.iter().map(|i| lib.items[*i].uid).collect()
            } else {
                Default::default()
            };
            Vec::new()
        }
        BulkMsg::Apply(BulkEdit::Delete) if !state.library.confirm_delete => {
            state.library.confirm_delete = true;
            Vec::new()
        }
        BulkMsg::Apply(edit) if !state.library.selected.is_empty() => {
            vec![Effect::Library(LibraryEffect::Bulk(selected(state), edit))]
        }
        BulkMsg::Apply(_) => Vec::new(),
        BulkMsg::AskDelete(on) => {
            state.library.confirm_delete = on;
            Vec::new()
        }
        BulkMsg::AskAssignKeys(on) => {
            state.library.confirm_keys = on;
            Vec::new()
        }
        BulkMsg::AssignKeys => {
            state.library.confirm_keys = false;
            vec![Effect::Library(LibraryEffect::AssignKeys)]
        }
        BulkMsg::MoveOne(uid, edit) => {
            vec![Effect::Library(LibraryEffect::Bulk(vec![uid], edit))]
        }
        BulkMsg::Done(result) => done(state, result),
        BulkMsg::Undo => match state.library.undo.take() {
            Some(snapshot) => vec![Effect::Library(LibraryEffect::Undo(snapshot))],
            None => Vec::new(),
        },
        BulkMsg::Undone(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            let text = label(&state.lang, "library-bulk-undone").into_owned();
            notice(state, NoticeKind::Info, text);
            crate::browse::reload(&state.browser.selection)
        }
        BulkMsg::Undone(Err(e)) => {
            let text = label_args(&state.lang, "library-bulk-undo-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
        BulkMsg::FiltersLoaded(Ok((list, why))) => {
            state.library.filters = list;
            state.library.filters_problem = why;
            Vec::new()
        }
        BulkMsg::FiltersLoaded(Err(e)) => {
            notice(state, NoticeKind::Error, e);
            Vec::new()
        }
        BulkMsg::FilterName(text) => {
            state.library.filter_name = text;
            Vec::new()
        }
        BulkMsg::TagInput(text) => {
            state.library.tag_input = text;
            Vec::new()
        }
        BulkMsg::SaveFilter => save_current(state),
        BulkMsg::DeleteFilter(name) => {
            vec![Effect::Library(LibraryEffect::DeleteFilter(name))]
        }
        BulkMsg::OpenFilter(name) => {
            open_filter(state, &name);
            Vec::new()
        }
        BulkMsg::FiltersSaved(Ok(list)) => {
            state.library.filters = list;
            state.library.filter_name.clear();
            Vec::new()
        }
        BulkMsg::FiltersSaved(Err(e)) => {
            let text = label_args(
                &state.lang,
                "library-bulk-filter-save-failed",
                &[("error", &e)],
            );
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
    }
}
