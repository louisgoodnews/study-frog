use super::*;
use crate::model::ui_language::{label, label_args};

/// Stores the user pages after a save, or records the problem the save reported.
pub(in super::super) fn saved(
    state: &mut State,
    result: Result<Vec<UserPage>, String>,
) -> Vec<Effect> {
    let Some(edit) = state.help.edit.clone() else {
        return Vec::new();
    };
    match result {
        Ok(user) => {
            let trimmed = edit.name.trim();
            let page = PageRef::User(trimmed.to_owned());
            state.help.user = user;
            state.help.edit = None;
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label_args(&state.lang, "ui-misc-help-saved", &[("name", trimmed)]),
            });
            state.help = show(state.help.clone(), page, edit.original.is_none());
        }
        Err(e) => change(state, |ed| {
            ed.saving = false;
            ed.problem = Some(e);
        }),
    }
    Vec::new()
}

/// Asks to delete the current help page when it is a user page.
pub(in super::super) fn delete(state: &mut State) -> Vec<Effect> {
    match current(&state.help) {
        PageRef::User(file) => vec![Effect::Help(HelpEffect::Delete(file))],
        PageRef::Supplied(_) => Vec::new(),
    }
}

/// Stores the user pages after a delete and moves to the first help page.
pub(in super::super) fn deleted(
    state: &mut State,
    result: Result<Vec<UserPage>, String>,
) -> Vec<Effect> {
    match result {
        Ok(user) => {
            let first = PageRef::Supplied(crate::help_ui::FIRST_PAGE.to_owned());
            state.help.user = user;
            state.help.back = Vec::new();
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label(&state.lang, "ui-misc-help-deleted").into_owned(),
            });
            state.help = show(state.help.clone(), first, false);
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "ui-misc-help-delete-failed", &[("error", &e)]),
            });
        }
    }
    Vec::new()
}
