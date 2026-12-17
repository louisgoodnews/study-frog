use super::*;

#[test]
pub(super) fn navigation_needs_an_open_vault_and_closing_resets() {
    let (s, _) = update(
        State::default(),
        Msg::Vault(MsgVault::Navigate(Screen::Settings)),
    );
    assert_eq!(s.screen, Screen::Welcome, "no vault, no navigation");
    let s = open_vault("/v/a");
    let (s, _) = update(s, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    assert_eq!(s.screen, Screen::Rehearse);
    let (s, _) = update(s, Msg::Vault(MsgVault::CloseVault));
    assert!(s.vault.is_none() && s.screen == Screen::Welcome);
    assert!(!s.polling);
}

#[test]
pub(super) fn ticks_poll_once_at_a_time_and_only_with_a_vault() {
    assert_eq!(update(State::default(), Msg::Vault(MsgVault::Tick)).1, []);
    let s = open_vault("/v/a");
    let (s, fx) = update(s, Msg::Vault(MsgVault::Tick));
    assert_eq!(
        fx,
        [
            Effect::Vault(EffectVault::PollVault),
            Effect::Vault(EffectVault::CheckReminders)
        ]
    );
    assert!(s.polling);
    assert_eq!(
        update(s.clone(), Msg::Vault(MsgVault::Tick)).1,
        [],
        "no second poll while one is running"
    );

    let (s2, _) = update(s.clone(), Msg::Vault(MsgVault::VaultPolled(Ok(None))));
    assert!(!s2.polling && s2.vault == s.vault);
    let mut newer = info("/v/a");
    newer.name = "renamed".into();
    let (s3, _) = update(s, Msg::Vault(MsgVault::VaultPolled(Ok(Some(newer)))));
    assert_eq!(s3.vault.unwrap().name, "renamed");
    assert!(!s3.polling);
}

#[test]
pub(super) fn a_poll_result_after_closing_the_vault_is_dropped_and_errors_are_shown() {
    let (s, _) = update(
        State::default(),
        Msg::Vault(MsgVault::VaultPolled(Ok(Some(info("/v/a"))))),
    );
    assert!(s.vault.is_none());
    let (s, _) = update(
        open_vault("/v/a"),
        Msg::Vault(MsgVault::VaultPolled(Err("disk gone".into()))),
    );
    assert!(s.notice.unwrap().text.contains("disk gone"));
}

#[test]
pub(super) fn notices_can_be_dismissed_and_save_failures_are_reported() {
    let (s, _) = update(
        open_vault("/v/a"),
        Msg::Vault(MsgVault::AppSettingsSaved(Err("read-only".into()))),
    );
    assert!(s.notice.as_ref().unwrap().text.contains("read-only"));
    let (s, _) = update(s, Msg::Vault(MsgVault::DismissNotice));
    assert!(s.notice.is_none());
    assert!(
        update(
            State::default(),
            Msg::Vault(MsgVault::AppSettingsSaved(Ok(())))
        )
        .0
        .notice
        .is_none()
    );
}
