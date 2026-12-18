use super::*;

pub(super) fn set(m: &mut Model, a: AppearanceMsg) -> Vec<Effect> {
    apply(m, Msg::Appearance(a))
}

pub(super) fn saves(fx: &[Effect]) -> usize {
    fx.iter()
        .filter(|e| matches!(e, Effect::Vault(EffectVault::SaveAppSettings(_))))
        .count()
}

#[test]
pub(super) fn every_setting_is_stored_and_saved_when_it_changes_and_nothing_is_saved_when_it_does_not()
 {
    let mut m = Model::default();
    for (msg, check) in [
        (AppearanceMsg::Theme(ThemeChoice::Light), "theme"),
        (AppearanceMsg::Zoom(125), "zoom"),
        (AppearanceMsg::Text(110), "text"),
        (AppearanceMsg::Density(Density::Compact), "density"),
        (AppearanceMsg::Accent(Accent::Green), "accent"),
        (AppearanceMsg::HighContrast(true), "high contrast"),
        (AppearanceMsg::ReducedMotion(true), "motion"),
        (AppearanceMsg::Start(StartScreen::Library), "start"),
        (AppearanceMsg::SidebarFolded(true), "sidebar"),
        (AppearanceMsg::RememberWindow(false), "remember"),
    ] {
        let fx = set(&mut m, msg);
        assert_eq!(saves(&fx), 1, "{check} is saved");
        let again = set(&mut m, msg);
        assert_eq!(saves(&again), 0, "{check} unchanged: nothing to save");
    }
    let a = &m.state.app.appearance;
    assert_eq!(
        (a.theme, a.zoom, a.text, a.density, a.accent),
        (
            ThemeChoice::Light,
            125,
            110,
            Density::Compact,
            Accent::Green
        )
    );
    assert!(a.high_contrast && a.reduced_motion && a.sidebar_folded && !a.remember_window);
}

#[test]
pub(super) fn zoom_steps_through_the_sizes_stays_at_the_ends_and_resets() {
    let mut m = Model::default();
    set(&mut m, AppearanceMsg::ZoomStep(1));
    assert_eq!(m.state.app.appearance.zoom, 110);
    set(&mut m, AppearanceMsg::ZoomStep(1));
    assert_eq!(m.state.app.appearance.zoom, 125);
    set(&mut m, AppearanceMsg::ZoomStep(-1));
    set(&mut m, AppearanceMsg::ZoomStep(-1));
    set(&mut m, AppearanceMsg::ZoomStep(-1));
    assert_eq!(m.state.app.appearance.zoom, 90);
    for _ in 0..10 {
        set(&mut m, AppearanceMsg::ZoomStep(-1));
    }
    assert_eq!(m.state.app.appearance.zoom, 70, "the smallest");
    set(&mut m, AppearanceMsg::ZoomReset);
    assert_eq!(m.state.app.appearance.zoom, 100);
    set(&mut m, AppearanceMsg::Zoom(137));
    set(&mut m, AppearanceMsg::ZoomStep(1));
    assert_eq!(
        m.state.app.appearance.zoom, 150,
        "an odd size snaps to the nearest step"
    );
}

#[test]
pub(super) fn defaults_restore_the_look_but_keep_the_window_and_the_last_screen() {
    let mut m = Model::default();
    set(&mut m, AppearanceMsg::Accent(Accent::Pink));
    set(&mut m, AppearanceMsg::Zoom(150));
    m.state.app.appearance.last_screen = Some("board".into());
    let w = WindowState {
        width: 900,
        height: 700,
        x: Some(1),
        y: Some(2),
        maximized: false,
    };
    set(&mut m, AppearanceMsg::Window(w));
    set(&mut m, AppearanceMsg::Defaults);
    let a = &m.state.app.appearance;
    assert_eq!((a.accent, a.zoom), (Accent::Purple, 100));
    assert_eq!(
        (a.window, a.last_screen.as_deref()),
        (Some(w), Some("board"))
    );
}

#[test]
pub(super) fn the_window_is_saved_only_when_remembering_is_on_and_it_changed() {
    let mut a = Appearance::default();
    let w = WindowState {
        width: 1000,
        height: 700,
        x: Some(10),
        y: Some(20),
        maximized: false,
    };
    assert!(wants_window(&a, w));
    a.window = Some(w);
    assert!(!wants_window(&a, w), "the same window is not saved again");
    let max = WindowState {
        width: 1920,
        height: 1080,
        maximized: true,
        ..w
    };
    assert!(wants_window(&a, max), "becoming maximised is saved");
    let mut m = Model::default();
    m.state.app.appearance.window = Some(w);
    set(&mut m, AppearanceMsg::Window(max));
    assert_eq!(
        m.state.app.appearance.window,
        Some(WindowState {
            maximized: true,
            ..w
        }),
        "a maximised window keeps the size and place it had"
    );
    set(&mut m, AppearanceMsg::RememberWindow(false));
    let fx = set(
        &mut m,
        AppearanceMsg::Window(WindowState { width: 640, ..w }),
    );
    assert_eq!(saves(&fx), 0, "not remembering: nothing is saved");
    assert!(!wants_window(
        &m.state.app.appearance,
        WindowState { width: 1, ..w }
    ));
}
