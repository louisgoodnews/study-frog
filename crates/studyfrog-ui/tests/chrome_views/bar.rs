use super::*;

pub(super) const BAR: [&str; 9] = [
    "Show or hide the sidebar",
    "Switch vault",
    "Search items",
    "+ Create",
    "Import",
    "Notifications",
    "Help for this screen (F1)",
    "Application settings",
    "Profile and vault",
];

#[test]
pub(super) fn the_top_bar_has_every_control_named_and_the_sidebar_lists_the_screens() {
    let mut h = harness(open_model());
    h.run();
    for name in BAR {
        assert!(h.query_by_label(name).is_some(), "missing {name}");
    }
    for screen in [
        "Home",
        "Folders",
        "Items",
        "Calendar",
        "Board",
        "Achievements",
        "Reports",
        "Graph",
        "Rehearse",
        "Settings",
    ] {
        assert!(h.query_by_label(screen).is_some(), "sidebar lacks {screen}");
    }
    assert!(
        h.query_by_label("notes").is_some(),
        "the bar shows the vault name next to StudyFrog"
    );
    assert!(
        h.query_by_label("v").is_none() && h.query_by_label("/v/notes").is_none(),
        "the path is not shown, only the folder name"
    );
    assert_all_named(&h, "top bar");
}

#[test]
pub(super) fn without_a_vault_only_the_brand_and_help_are_shown() {
    let mut h = harness(Model::default());
    h.run();
    assert!(
        h.query_all_by_label("StudyFrog").count() >= 1
            && h.query_by_label("Help for this screen (F1)").is_some()
    );
    for gone in [
        "Search items",
        "+ Create",
        "Notifications",
        "Show or hide the sidebar",
        "Folders",
        "Items",
    ] {
        assert!(h.query_by_label(gone).is_none(), "{gone} needs a vault");
    }
    assert_all_named(&h, "welcome bar");
}

#[test]
pub(super) fn the_sidebar_toggle_hides_and_shows_the_screen_list() {
    let mut h = harness(open_model());
    h.run();
    h.get_by_label("Show or hide the sidebar").click();
    h.run();
    assert!(h.query_by_label("Calendar").is_none(), "folded away");
    h.get_by_label("Show or hide the sidebar").click();
    h.run();
    h.get_by_label("Calendar").click();
    h.run();
    assert_eq!(h.state().0.state.screen, Screen::Calendar);
}

#[test]
pub(super) fn the_bell_shows_a_badge_and_a_list_of_notices_and_clicking_elsewhere_closes_it() {
    let mut m = open_model();
    apply(&mut m, Msg::Chrome(ChromeMsg::SearchEdited("q".into())));
    apply(
        &mut m,
        Msg::Chrome(ChromeMsg::SearchResults(
            "q".into(),
            Err("Disk is full".into()),
        )),
    );
    apply(&mut m, Msg::Chrome(ChromeMsg::SearchClear));
    let mut h = harness(m);
    h.run();
    h.get_by_label("Notifications").click();
    h.run();
    assert_eq!(h.state().0.state.chrome.menu, Some(Menu::Notifications));
    assert!(h.query_all_by_label("Search failed: Disk is full").count() >= 1);
    assert_eq!(
        unread(&h.state().0.state.chrome),
        1,
        "opening the list does not mark anything read"
    );
    h.get_by_label("Calendar").click();
    h.run();
    assert_eq!(
        h.state().0.state.chrome.menu,
        None,
        "a click outside closes the menu"
    );
}

#[test]
pub(super) fn the_create_button_opens_the_create_dialog() {
    let mut h = harness(open_model());
    h.run();
    h.get_by_label("+ Create").click();
    h.run_steps(8);
    assert!(matches!(h.state().0.state.modal, Some(Modal::Create(_))));
    assert!(
        h.query_by_label("Title").is_some(),
        "the dialog is on screen"
    );
}
