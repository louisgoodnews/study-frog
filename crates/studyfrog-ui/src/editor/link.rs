//! Following a wikilink in the editor: open the item it names, or say why it cannot.
use super::*;

/// The link's target is resolved: its item opens, or an error notice says why it could not.
pub(super) fn link_resolved(
    state: &mut State,
    target: &str,
    result: Result<Option<Uid>, String>,
) -> Vec<Effect> {
    match result {
        Ok(Some(uid)) => open_item(state, uid),
        Ok(None) => {
            notice(
                state,
                NoticeKind::Error,
                format!("No item is titled \"{target}\"."),
            );
            Vec::new()
        }
        Err(e) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not follow the link: {e}"),
            );
            Vec::new()
        }
    }
}
