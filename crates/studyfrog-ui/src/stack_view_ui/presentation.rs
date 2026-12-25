//! The presentation choice of a deck (STORY-0258). The stack page's menu asks; the service writes the deck's
//! `_stack.toml`. Only the user's own choice reaches here. Pure.

use studyfrog_core::presentation::Presentation;

use crate::effect::{Effect, EffectVault};
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State, VaultInfo};

/// Messages of the presentation menu on a stack page.
#[derive(Debug, Clone, PartialEq)]
pub enum PresentationMsg {
    /// Give the deck at this folder a presentation.
    Set(String, Presentation),
    /// The presentation was written (or not).
    Applied(Result<Box<VaultInfo>, String>),
}

/// The presentation message's state change and the effects it starts.
pub fn update(state: &mut State, msg: PresentationMsg) -> Vec<Effect> {
    match msg {
        PresentationMsg::Set(folder, p) => {
            let effect = Effect::Vault(EffectVault::SetPresentation(folder, p));
            vec![effect]
        }
        PresentationMsg::Applied(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            crate::browse::reload(&state.browser.selection)
        }
        PresentationMsg::Applied(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "ui-items-pres-set-failed", &[("error", &e)]),
            });
            Vec::new()
        }
    }
}
