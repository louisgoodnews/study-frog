//! Opening a vault and the first screen: reading the saved settings, the vault dialog's invitation, opening a path and
//! what the vault's opening shows. Pure.
use crate::effect::EffectVault;

use studyfrog_core::settings::{AppSettings, with_opened_vault};

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, Screen, State, VaultInfo};
use crate::view::wizard::types::WizardEffect;

/// Builds a notice of the given kind carrying the text.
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

/// Start-up: the saved settings are kept, and the last vault is opened (or the invitation shown).
pub(crate) fn started(
    state: &mut State,
    app: studyfrog_core::settings::AppSettings,
    error: Option<String>,
) -> Vec<Effect> {
    let last = app.vault.clone();
    state.notice =
        error.and_then(|e| notice(NoticeKind::Error, format!("App settings not used: {e}")));
    if let Some(text) = &app.library_columns {
        state.library.columns = crate::library_ui::columns_from_text(text);
    }
    state.path_input = last.clone().unwrap_or_default();
    state.app = app;
    crate::appearance_ui::on_start(state);
    let mut effects = match last {
        Some(path) => open(state, path),
        None => {
            state.toasts = vec![vault_toast()];
            Vec::new()
        }
    };
    // The speech probe runs at start-up too, so push-to-talk is ready without a visit to Settings (STORY-0323).
    effects.push(Effect::Wizard(WizardEffect::Probe));
    effects
}

/// Opens the vault whose path is typed in the path field.
pub(crate) fn open_typed_path(state: &mut State) -> Vec<Effect> {
    let path = state.path_input.trim().to_owned();
    if path.is_empty() {
        state.notice = notice(NoticeKind::Error, "Enter the path of a vault folder first.");
        return Vec::new();
    }
    open(state, path)
}

/// Asks the worker to open the vault at `path`, unless one is already being opened.
pub(crate) fn open(state: &mut State, path: String) -> Vec<Effect> {
    if state.opening {
        return Vec::new();
    }
    state.opening = true;
    state.notice = None;
    vec![Effect::Vault(EffectVault::OpenVault(path))]
}

/// The vault opened: its settings are saved, the home screen loads, and the first boot starts the wizard.
pub(crate) fn vault_opened(state: &mut State, result: Result<VaultInfo, String>) -> Vec<Effect> {
    match result {
        Ok(info) => opened(state, info),
        Err(e) => {
            state.notice = notice(NoticeKind::Error, format!("Could not open the vault: {e}"));
            state.opening = false;
            state.screen = Screen::Welcome;
            state.vault = None;
            Vec::new()
        }
    }
}

/// The vault's info is kept, the home screen is shown and the screen's data loads.
fn opened(state: &mut State, info: VaultInfo) -> Vec<Effect> {
    // No vault remembered before means this is the first boot: the setup wizard starts after the vault (STORY-0212).
    let first_boot = state.app.first_run;
    state.app = AppSettings {
        first_run: false,
        ..with_opened_vault(&state.app, &info.root)
    };
    state.screen = Screen::Home;
    state.home = None;
    state.reminder_ticks = 0;
    state.modal = None;
    state.toasts = Vec::new();
    state.vault = Some(info);
    state.opening = false;
    state.notice = None;
    let mut effects = vec![
        Effect::Vault(EffectVault::SaveAppSettings(state.app.clone())),
        Effect::Vault(EffectVault::LoadHome),
        Effect::Vault(EffectVault::LoadSubjects),
        Effect::Folders(crate::folders_types::FolderEffect::Scan),
        crate::pdf_library_ui::load(),
    ];
    effects.extend(crate::appearance_ui::go_start(state));
    if first_boot {
        effects.extend(crate::view::wizard::update::first_boot(state));
    }
    effects
}
