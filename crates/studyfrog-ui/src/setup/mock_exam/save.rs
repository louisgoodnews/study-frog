//! Saving a mock exam as a note (STORY-0186): the request, and the outcome shown to the user. Works on the state in
//! place.

use super::apply::edit;
use super::{MockExamEffect, MockExamUi};
use crate::effect::Effect;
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
                text: format!("The exam was saved as a note: {path}"),
            }
        }
        Err(e) => Notice {
            kind: NoticeKind::Error,
            text: format!("The exam could not be saved: {e}"),
        },
    };
    state.notice = Some(notice);
    Vec::new()
}
