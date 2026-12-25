//! Moving a stack: applying the result of the move to the state, the open stack and the editor with it.

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{NoticeKind, Selection, State, VaultInfo};

use super::notice;

/// Apply the result of a stack move: the vault info, the new folder of the stack and of what is in it, then reload the browser.
pub(super) fn stack_moved(
    state: &mut State,
    result: Result<Box<(VaultInfo, String, String)>, String>,
) -> Vec<Effect> {
    match result {
        Ok(boxed) => {
            let (info, src, dst) = *boxed;
            state.vault = Some(info);
            state.library.stale = true;
            if let Selection::Stack(f) = &mut state.browser.selection {
                if *f == src {
                    *f = dst.clone();
                } else if let Some(rest) = f.strip_prefix(&format!("{src}/")) {
                    *f = format!("{dst}/{rest}");
                }
            }
            if let Some(e) = &mut state.editor
                && let Some(rest) = e.path.strip_prefix(&format!("{src}/"))
            {
                e.path = format!("{dst}/{rest}");
            }
            crate::browse::reload(&state.browser.selection)
        }
        Err(e) => {
            let text = label_args(&state.lang, "ui-items-stack-move-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
    }
}
