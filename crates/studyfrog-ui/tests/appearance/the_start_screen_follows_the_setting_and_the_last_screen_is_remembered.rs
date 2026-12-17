use super::*;

#[test]
pub(super) fn the_start_screen_follows_the_setting_and_the_last_screen_is_remembered() {
    let mut a = Appearance::default();
    assert_eq!(start_screen(&a), Screen::Home);
    a.start = StartScreen::Library;
    assert_eq!(start_screen(&a), Screen::Library);
    a.start = StartScreen::Last;
    assert_eq!(start_screen(&a), Screen::Home, "nothing remembered yet");
    a.last_screen = Some("calendar".into());
    assert_eq!(start_screen(&a), Screen::Calendar);
    a.last_screen = Some("nonsense".into());
    assert_eq!(start_screen(&a), Screen::Home);

    let (_v, mut m, mut w) = opened("appearance-last");
    set(&mut m, AppearanceMsg::Start(StartScreen::Last));
    send(
        &mut m,
        &mut w,
        Msg::Vault(MsgVault::Navigate(Screen::Board)),
    );
    assert_eq!(m.state.app.appearance.last_screen.as_deref(), Some("board"));
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Reports)));
    assert_eq!(saves(&fx), 1, "the new last screen is saved");
    assert_eq!(
        m.state.app.appearance.last_screen.as_deref(),
        Some("reports")
    );
}

#[test]
pub(super) fn a_vault_opens_on_the_chosen_screen_and_the_sidebar_starts_folded_when_asked() {
    let mut m = Model::default();
    m.state.app.appearance.start = StartScreen::Library;
    m.state.app.appearance.sidebar_folded = true;
    let app = m.state.app.clone();
    apply(&mut m, Msg::Vault(MsgVault::Started { app, error: None }));
    assert!(m.state.chrome.sidebar_hidden, "folded at start");
    m.state.app.tutorial_offered = true;
    apply(
        &mut m,
        Msg::Vault(MsgVault::VaultOpened(Ok(common::views::info()))),
    );
    assert_eq!(m.state.screen, Screen::Library);
    m.state.app.appearance.start = StartScreen::Home;
    apply(
        &mut m,
        Msg::Vault(MsgVault::VaultOpened(Ok(common::views::info()))),
    );
    assert_eq!(m.state.screen, Screen::Home);
}
