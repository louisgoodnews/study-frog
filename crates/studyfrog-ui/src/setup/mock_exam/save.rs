//! Saving a mock exam as a note (STORY-0186): the request, and the outcome shown to the user. Works on the state in
//! place.

use super::apply::edit;
use super::{MockExamEffect, MockExamUi};
use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State};

/// The request that saves the open exam as a note. Nothing happens when no exam is open.
pub(super) fn save(state: &mut State) -> Vec<Effect> {
    let Some(ui) = state.rehearse.mock.as_ref() else {
        return Vec::new();
    };
    let Some(g) = ui.result.as_ref() else {
        return Vec::new();
    };
    vec![Effect::MockExam(MockExamEffect::Save {
        folder: ui.folder.clone(),
        title: ui.title.clone(),
        exam: Box::new(g.exam.clone()),
        keys: g.keys.clone(),
    })]
}

/// The outcome of the save: the path is kept on the panel and shown as a notice.
pub(super) fn saved(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    let notice = match result {
        Ok(path) => {
            edit(state, |ui| MockExamUi {
                saved: Some(path.clone()),
                ..ui
            });
            Notice {
                kind: NoticeKind::Info,
                text: label_args(&state.lang, "games-mock-saved-note", &[("path", &path)]),
            }
        }
        Err(e) => Notice {
            kind: NoticeKind::Error,
            text: label_args(&state.lang, "games-mock-save-failed", &[("error", &e)]),
        },
    };
    state.notice = Some(notice);
    Vec::new()
}
