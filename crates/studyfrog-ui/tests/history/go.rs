use super::*;

pub(super) fn go(m: &mut Model, h: HistoryMsg) -> Vec<studyfrog_ui::effect::Effect> {
    apply(m, Msg::Chrome(ChromeMsg::History(h)))
}

pub(super) fn places(m: &Model) -> Vec<Place> {
    m.state.history.entries.clone()
}

#[test]
pub(super) fn places_are_noted_in_order_and_repeats_are_not() {
    let mut m = open_model(); // opens the vault (Home) and goes to the Library
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    assert_eq!(
        places(&m),
        [
            Place::Screen(Screen::Home),
            Place::Screen(Screen::Library),
            Place::Screen(Screen::Calendar),
            Place::Screen(Screen::Library),
            Place::Stack("french".into()),
        ]
    );
    assert_eq!(m.state.history.at, 4);
    assert!(can_back(&m.state.history) && !can_forward(&m.state.history));
}

#[test]
pub(super) fn back_and_forward_walk_the_places_without_adding_new_ones() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let before = places(&m); // Home, Library, Calendar, Library, French
    go(&mut m, HistoryMsg::Back);
    assert_eq!(m.state.screen, Screen::Library);
    assert_eq!(m.state.history.at, 3);
    go(&mut m, HistoryMsg::Back);
    assert_eq!(m.state.screen, Screen::Calendar);
    assert!(can_forward(&m.state.history));
    go(&mut m, HistoryMsg::Forward);
    go(&mut m, HistoryMsg::Forward);
    assert_eq!(m.state.screen, Screen::Library);
    assert_eq!(
        m.state.browser.selection,
        Selection::Stack("french".into()),
        "the stack is selected again"
    );
    assert_eq!(places(&m), before, "travelling adds nothing");
    assert_eq!(m.state.history.at, 4);
}

#[test]
pub(super) fn going_somewhere_new_after_back_drops_the_places_ahead() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Board)));
    go(&mut m, HistoryMsg::Back);
    go(&mut m, HistoryMsg::Back);
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Reports)));
    assert_eq!(
        places(&m),
        [
            Place::Screen(Screen::Home),
            Place::Screen(Screen::Library),
            Place::Screen(Screen::Reports)
        ]
    );
    assert!(!can_forward(&m.state.history));
}

#[test]
pub(super) fn a_jump_goes_straight_to_a_place_and_only_fifty_are_kept() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Board)));
    go(&mut m, HistoryMsg::Go(0));
    assert_eq!((m.state.screen, m.state.history.at), (Screen::Home, 0));
    go(&mut m, HistoryMsg::Go(99));
    assert_eq!(m.state.history.at, 0, "no such place: nothing happens");
    for i in 0..MAX + 10 {
        let screen = if i % 2 == 0 {
            Screen::Board
        } else {
            Screen::Calendar
        };
        apply(&mut m, Msg::Vault(MsgVault::Navigate(screen)));
    }
    assert_eq!(m.state.history.entries.len(), MAX);
    assert_eq!(m.state.history.at, MAX - 1);
}

#[test]
pub(super) fn a_new_vault_starts_a_new_history() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    assert!(m.state.history.entries.len() >= 3);
    let mut other = common::views::info();
    other.root = "/v/other".into();
    apply(&mut m, Msg::Vault(MsgVault::VaultOpened(Ok(other))));
    assert_eq!(places(&m), [Place::Screen(Screen::Home)]);
}
