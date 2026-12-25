//! Checking the vault for changes while the app is open. Pure.
use crate::effect::EffectEditor;
use crate::effect::EffectVault;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, Screen, State, VaultInfo};

/// Builds a notice of the given kind carrying the text.
fn notice(kind: NoticeKind, text: impl Into<String>) -> Option<Notice> {
    Some(Notice {
        kind,
        text: text.into(),
    })
}

/// About once a second: check the open vault for changes unless a check is running.
pub fn tick(state: &mut State) -> Vec<Effect> {
    if state.vault.is_some() && !state.polling {
        state.polling = true;
        vec![Effect::Vault(EffectVault::PollVault)]
    } else {
        Vec::new()
    }
}

/// A change check finished: refresh what depends on the vault.
pub fn vault_polled(state: &mut State, result: Result<Option<VaultInfo>, String>) -> Vec<Effect> {
    state.polling = false;
    match result {
        Ok(Some(info)) if state.vault.is_some() => {
            let mut effects = crate::browse::reload(&state.browser.selection);
            effects.push(crate::pdf_library_ui::load());
            state.vault = Some(info);
            if state.screen == Screen::Graph {
                effects.push(Effect::Editor(EffectEditor::LoadGraph));
            }
            if state.screen == Screen::Rehearse {
                effects.extend(crate::setup::refresh_preview_in_place(state));
            }
            effects
        }
        Ok(_) => Vec::new(),
        Err(e) => {
            let text = label_args(&state.lang, "ui-misc-poll-failed", &[("error", &e)]);
            state.notice = notice(NoticeKind::Error, text);
            Vec::new()
        }
    }
}
