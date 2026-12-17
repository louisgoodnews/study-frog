use super::*;

#[test]
pub(super) fn items_are_remembered_with_their_titles_and_reopened_and_unsaved_changes_are_saved_before_leaving()
 {
    let (_v, mut m, mut w) = opened("history-items");
    send(&mut m, &mut w, Msg::Browse(MsgBrowse::OpenItem(Uid(12))));
    let item = Place::Item(Uid(12));
    assert_eq!(places(&m).last(), Some(&item));
    assert_eq!(label(&m.state, &item), "Item: C");
    send(
        &mut m,
        &mut w,
        Msg::Vault(MsgVault::Navigate(Screen::Calendar)),
    );
    let fx = go(&mut m, HistoryMsg::Back);
    common::run_to_idle(&mut m, &mut w, fx);
    assert_eq!(m.state.screen, Screen::Editor, "the item is open again");
    let n = places(&m).len();
    apply(
        &mut m,
        Msg::Editor(MsgEditor::Edit(studyfrog_ui::msg::EditAction::Title(
            "changed".into(),
        ))),
    );
    let fx = go(&mut m, HistoryMsg::Go(0));
    assert!(
        fx.iter().any(|e| matches!(
            e,
            studyfrog_ui::effect::Effect::Editor(EffectEditor::SaveDocument { .. })
        )),
        "the changes are saved first"
    );
    assert_eq!(m.state.screen, Screen::Editor, "and the jump waits for it");
    assert_eq!(places(&m).len(), n);
    common::run_to_idle(&mut m, &mut w, fx);
    assert_ne!(m.state.screen, Screen::Editor, "then it goes");
}

#[test]
pub(super) fn the_bar_has_back_forward_and_a_history_list_that_jumps() {
    let mut m = open_model();
    m.state.toasts.clear();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label("Forward (Alt+Right)").is_some());
    h.get_by_label("History").click();
    h.run();
    // The sidebar and the list both name the screens.
    assert!(h.query_all_by_label("Calendar").count() >= 2);
    assert!(h.query_all_by_label("Home").count() >= 2);
    h.get_by_label("Back (Alt+Left)").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Library);
    h.get_by_label("History").click();
    h.run();
    h.get_all_by_role_and_label(eframe::egui::accesskit::Role::Button, "Home")
        .last()
        .unwrap()
        .click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Home);
}

#[test]
pub(super) fn alt_left_and_alt_right_go_back_and_forward() {
    use eframe::egui::{Key, Modifiers};
    let mut m = open_model();
    m.state.toasts.clear();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    let mut h = harness(m);
    h.run();
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Library);
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowRight);
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Calendar);
}
