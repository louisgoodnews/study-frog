//! The presentation choice of a deck (STORY-0258). The stack page's menu asks; the service writes the deck's
//! `_stack.toml`. Only the user's own choice reaches here. Pure.

use studyfrog_core::presentation::Presentation;

use crate::effect::{Effect, EffectVault};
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
pub fn update(state: State, msg: PresentationMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    match msg {
        PresentationMsg::Set(folder, p) => {
            let effect = Effect::Vault(EffectVault::SetPresentation(folder, p));
            (state, vec![effect])
        }
        PresentationMsg::Applied(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            let reload = crate::browse::reload(&state.browser.selection);
            (state, reload)
        }
        PresentationMsg::Applied(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not set the presentation: {e}"),
            });
            (state, Vec::new())
        }
    }
}
