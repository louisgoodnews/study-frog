//! Opening a vault and the first screen: reading the saved settings, the vault dialog's invitation, opening a path and
//! what the vault's opening shows. Pure.
use crate::effect::EffectVault;

use studyfrog_core::settings::{AppSettings, with_opened_vault};

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, Screen, State, VaultInfo};
use crate::view::wizard::types::WizardEffect;

pub(crate) fn notice(kind: NoticeKind, text: impl Into<String>) -> Option<Notice> {
    Some(Notice {
        kind,
        text: text.into(),
    })
}

/// The in-app invitation to choose a vault, shown instead of asking for a path up front.
fn vault_toast() -> crate::modal::Toast {
    crate::modal::Toast {
        title: "Set up your vault".to_owned(),
        detail: "Choose the folder StudyFrog keeps your notes in.".to_owned(),
        action: crate::modal::ToastAction::OpenVaultDialog,
        expires_ms: None,
    }
}

pub(crate) fn started(
    state: State,
    app: studyfrog_core::settings::AppSettings,
    error: Option<String>,
) -> (State, Vec<Effect>) {
    let notice =
        error.and_then(|e| notice(NoticeKind::Error, format!("App settings not used: {e}")));
    let last = app.vault.clone();
    let mut library = state.library.clone();
    if let Some(text) = &app.library_columns {
        library.columns = crate::library_ui::columns_from_text(text);
    }
    let state = crate::appearance_ui::on_start(State {
        path_input: last.clone().unwrap_or_default(),
        app,
        notice,
        library,
        ..state
    });
    let (state, mut effects) = match last {
        Some(path) => open(state, path),
        None => (
            State {
                toasts: vec![vault_toast()],
                ..state
            },
            Vec::new(),
        ),
    };
    // The speech probe runs at start-up too, so push-to-talk is ready without a visit to Settings (STORY-0323).
    effects.push(Effect::Wizard(WizardEffect::Probe));
    (state, effects)
}

pub(crate) fn open_typed_path(state: State) -> (State, Vec<Effect>) {
    let path = state.path_input.trim().to_owned();
    if path.is_empty() {
        let notice = notice(NoticeKind::Error, "Enter the path of a vault folder first.");
        return (State { notice, ..state }, Vec::new());
    }
    open(state, path)
}

pub(crate) fn open(state: State, path: String) -> (State, Vec<Effect>) {
    if state.opening {
        return (state, Vec::new());
    }
    (
        State {
            opening: true,
            notice: None,
            ..state
        },
        vec![Effect::Vault(EffectVault::OpenVault(path))],
    )
}

pub(crate) fn vault_opened(
    state: State,
    result: Result<VaultInfo, String>,
) -> (State, Vec<Effect>) {
    match result {
        Ok(info) => {
            // No vault remembered before means this is the first boot: the setup wizard starts after the vault (STORY-0212).
            let first_boot = state.app.first_run;
            let app = AppSettings {
                first_run: false,
                ..with_opened_vault(&state.app, &info.root)
            };
            let state = State {
                screen: Screen::Home,
                home: None,
                reminder_ticks: 0,
                modal: None,
                toasts: Vec::new(),
                vault: Some(info),
                app,
                opening: false,
                notice: None,
                ..state
            };
            let (state, go) = crate::appearance_ui::go_start(state);
            let mut effects = vec![
                Effect::Vault(EffectVault::SaveAppSettings(state.app.clone())),
                Effect::Vault(EffectVault::LoadHome),
                Effect::Vault(EffectVault::LoadSubjects),
                Effect::Folders(crate::folders_types::FolderEffect::Scan),
                crate::pdf_library_ui::load(),
            ];
            effects.extend(go);
            let (state, wizard) = if first_boot {
                crate::view::wizard::update::first_boot(state)
            } else {
                (state, Vec::new())
            };
            effects.extend(wizard);
            (state, effects)
        }
        Err(e) => {
            let notice = notice(NoticeKind::Error, format!("Could not open the vault: {e}"));
            (
                State {
                    opening: false,
                    screen: Screen::Welcome,
                    vault: None,
                    notice,
                    ..state
                },
                Vec::new(),
            )
        }
    }
}
