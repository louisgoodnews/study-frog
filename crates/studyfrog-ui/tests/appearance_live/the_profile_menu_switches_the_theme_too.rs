use super::*;

#[test]
pub(super) fn the_profile_menu_switches_the_theme_too() {
    let mut m = open_model();
    m.state.toasts.clear();
    let mut h = harness(m);
    h.run();
    h.get_by_label("Profile and vault").click();
    h.run();
    h.get_by_label("Theme: Dark").click();
    h.run();
    assert_eq!(h.state().0.state.app.appearance.theme, ThemeChoice::Dark);
}
