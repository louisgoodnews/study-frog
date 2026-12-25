//! The format-comparison switch of a deck (STORY-0260). Off by default; the stack page's menu asks, and the service
//! writes the deck's `_stack.toml`. Only the user's own choice reaches here. Pure.

use crate::effect::{Effect, EffectVault};
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State, VaultInfo};

/// Messages of the format-comparison switch on a stack page.
#[derive(Debug, Clone, PartialEq)]
pub enum FormatMsg {
    /// Turn the comparison on or off for the deck at this folder.
    Set(String, bool),
    /// The setting was written (or not).
    Applied(Result<Box<VaultInfo>, String>),
}

/// The switch message's state change and the effects it starts.
pub fn update(state: &mut State, msg: FormatMsg) -> Vec<Effect> {
    match msg {
        FormatMsg::Set(folder, on) => {
            let effect = Effect::Vault(EffectVault::SetFormatComparison(folder, on));
            vec![effect]
        }
        FormatMsg::Applied(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            crate::browse::reload(&state.browser.selection)
        }
        FormatMsg::Applied(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "ui-items-format-set-failed", &[("error", &e)]),
            });
            Vec::new()
        }
    }
}
