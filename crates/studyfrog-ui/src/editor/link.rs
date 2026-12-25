//! Following a wikilink in the editor: open the item it names, or say why it cannot.
use super::*;
use crate::model::ui_language::label_args;

/// The link's target is resolved: its item opens, or an error notice says why it could not.
pub(super) fn link_resolved(
    state: &mut State,
    target: &str,
    result: Result<Option<Uid>, String>,
) -> Vec<Effect> {
    match result {
        Ok(Some(uid)) => open_item(state, uid),
        Ok(None) => {
            let text = label_args(&state.lang, "ui-editor-link-missing", &[("target", target)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
        Err(e) => {
            let text = label_args(&state.lang, "ui-editor-link-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
    }
}
