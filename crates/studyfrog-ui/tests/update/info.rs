use super::*;

pub(super) fn info(root: &str) -> VaultInfo {
    VaultInfo {
        root: root.to_owned(),
        name: root.rsplit('/').next().unwrap().to_owned(),
        overview: VaultOverview::default(),
        settings: vault_settings_default(),
        settings_error: None,
    }
}

pub(super) fn run(state: State, msgs: Vec<Msg>) -> (State, Vec<Effect>) {
    msgs.into_iter()
        .fold((state, Vec::new()), |(s, mut fx), m| {
            let (s, more) = update(s, m);
            fx.extend(more);
            (s, fx)
        })
}

pub(super) fn open_vault(path: &str) -> State {
    update(
        State::default(),
        Msg::Vault(MsgVault::VaultOpened(Ok(info(path)))),
    )
    .0
}

#[test]
pub(super) fn starting_with_a_remembered_vault_opens_it() {
    let app = AppSettings {
        vault: Some("/v/notes".into()),
        recent: vec!["/v/notes".into()],
        ..AppSettings::default()
    };
    let (s, fx) = update(
        State::default(),
        Msg::Vault(MsgVault::Started { app, error: None }),
    );
    assert_eq!((s.path_input.as_str(), s.opening), ("/v/notes", true));
    assert_eq!(fx.len(), 2, "the vault opens and the speech probe runs");
    assert_eq!(
        fx[0],
        Effect::Vault(EffectVault::OpenVault("/v/notes".into()))
    );
    assert_eq!(format!("{:?}", fx[1]), "Wizard(Probe)");
    let (_, fresh) = update(
        State::default(),
        Msg::Vault(MsgVault::Started {
            app: AppSettings::default(),
            error: None,
        }),
    );
    assert_eq!(format!("{fresh:?}"), "[Wizard(Probe)]");
}

#[test]
pub(super) fn unreadable_app_settings_are_reported_but_not_fatal() {
    let (s, fx) = update(
        State::default(),
        Msg::Vault(MsgVault::Started {
            app: AppSettings::default(),
            error: Some("bad".into()),
        }),
    );
    assert!(s.screen == Screen::Welcome && format!("{fx:?}") == "[Wizard(Probe)]");
    let n = s.notice.unwrap();
    assert_eq!(n.kind, NoticeKind::Error);
    assert!(n.text.contains("bad"));
}

#[test]
pub(super) fn opening_needs_a_path_and_ignores_double_clicks() {
    let (s, fx) = run(
        State::default(),
        vec![
            Msg::Vault(MsgVault::PathEdited("   ".into())),
            Msg::Vault(MsgVault::OpenVaultClicked),
        ],
    );
    assert!(fx.is_empty() && !s.opening);
    assert_eq!(s.notice.unwrap().kind, NoticeKind::Error);

    let (s, fx) = run(
        State::default(),
        vec![
            Msg::Vault(MsgVault::PathEdited(" /v/a ".into())),
            Msg::Vault(MsgVault::OpenVaultClicked),
            Msg::Vault(MsgVault::OpenVaultClicked),
        ],
    );
    assert!(s.opening);
    assert_eq!(
        fx,
        [Effect::Vault(EffectVault::OpenVault("/v/a".into()))],
        "the second click is ignored while opening"
    );
}

#[test]
pub(super) fn a_successful_open_shows_the_library_remembers_the_vault_and_saves_it() {
    let (s, fx) = update(
        State::default(),
        Msg::Vault(MsgVault::VaultOpened(Ok(info("/v/a")))),
    );
    assert_eq!((s.screen, s.opening), (Screen::Home, false));
    assert_eq!(s.app.vault.as_deref(), Some("/v/a"));
    assert!(s.notice.is_none(), "opening a vault is not announced");
    assert_eq!(fx.len(), 6);
    assert!(
        matches!(fx.last(), Some(Effect::Notifications(_))),
        "the vault's stored notifications are asked for"
    );
    assert!(
        matches!(&fx[0], Effect::Vault(EffectVault::SaveAppSettings(a)) if a.recent == ["/v/a"])
    );
    assert_eq!(
        fx[1],
        Effect::Vault(EffectVault::LoadHome),
        "the home screen asks what is ready"
    );
}

#[test]
pub(super) fn a_failed_open_returns_to_the_welcome_screen_with_the_reason() {
    let (s, _) = run(
        State {
            opening: true,
            ..State::default()
        },
        vec![Msg::Vault(MsgVault::VaultOpened(Err(
            "no such folder".into()
        )))],
    );
    assert!(!s.opening && s.vault.is_none() && s.screen == Screen::Welcome);
    assert!(s.notice.unwrap().text.contains("no such folder"));
}
