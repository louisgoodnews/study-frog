use super::*;

#[test]
pub(super) fn the_bar_is_on_screen_in_both_modes_and_named_for_assistive_technology() {
    let mut h = harness(model());
    h.run_steps(3);
    for name in [
        "Standard",
        "Query",
        "Search titles (Ctrl+F or /)",
        "Type",
        "Status",
        "Priority",
    ] {
        assert!(h.query_by_label(name).is_some(), "{name}");
    }
    assert_all_named(&h, "standard bar");
    h.get_by_label("Query").click();
    h.run_steps(3);
    assert!(h.state().0.state.library.search.mode == SearchMode::Query);
    assert!(
        h.query_by_label("Query text (Ctrl+F or /)").is_some()
            && h.query_by_label("Search titles (Ctrl+F or /)").is_none()
    );
    send(&mut h.state_mut().0, SearchMsg::Query("status = ".into()));
    h.run_steps(3);
    assert!(
        h.query_by_label_contains("Column ").is_some(),
        "the error is shown under the box"
    );
}

#[test]
pub(super) fn ctrl_f_in_the_library_focuses_the_search_titles_field() {
    use eframe::egui;
    let mut h = harness(model());
    h.run_steps(3);
    assert!(h.ctx.memory(|m| m.focused()).is_none());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run_steps(2);
    assert!(
        h.ctx.memory(|m| m.focused()).is_some(),
        "Ctrl+F focuses the search field"
    );
}
