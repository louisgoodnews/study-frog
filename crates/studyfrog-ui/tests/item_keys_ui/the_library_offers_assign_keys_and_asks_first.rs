use super::*;

#[test]
pub(super) fn the_library_offers_assign_keys_and_asks_first() {
    let (_vault, mut m, mut w) = opened("keys-view");
    send(
        &mut m,
        &mut w,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(
        &mut m,
        &mut w,
        Msg::Browse(MsgBrowse::Select(studyfrog_ui::state::Selection::Inbox)),
    );
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("More…").click();
    h.run_steps(2);
    h.get_by_label("Assign keys…").click();
    h.run_steps(2);
    let fx = h.state().1.clone();
    assert!(
        h.state().0.state.library.confirm_keys,
        "the button only asks"
    );
    assert!(!fx.contains(&studyfrog_ui::effect::Effect::Library(
        LibraryEffect::AssignKeys
    )));
    assert!(
        h.query_all_by_label("Assign keys").count() >= 1,
        "the confirmation"
    );
    assert!(h.query_all_by_label("Cancel").count() >= 1);
}

#[test]
pub(super) fn the_item_page_shows_the_key_with_a_copy_button() {
    let (_vault, mut m, mut w) = opened("keys-page");
    send(
        &mut m,
        &mut w,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(&mut m, &mut w, bulk(BulkMsg::AssignKeys));
    send(&mut m, &mut w, Msg::Browse(MsgBrowse::OpenItem(Uid(11))));
    assert_eq!(m.state.screen, Screen::Editor);
    let mut h = harness(m);
    h.run_steps(2);
    assert!(
        h.query_all_by_label("FLASHCARD_2").count() >= 1,
        "the key badge"
    );
    assert!(h.query_all_by_label("Copy key").count() >= 1);
}
