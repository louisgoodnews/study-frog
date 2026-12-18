use super::*;

/// Applies an appearance change to the appearance settings.
pub(in super::super) fn changed(a: &mut Appearance, msg: AppearanceMsg) {
    match msg {
        AppearanceMsg::Theme(t) => a.theme = t,
        AppearanceMsg::Zoom(z) => a.zoom = z,
        AppearanceMsg::ZoomStep(by) => a.zoom = step_of(&ZOOMS, a.zoom, by),
        AppearanceMsg::ZoomReset => a.zoom = 100,
        AppearanceMsg::Text(t) => a.text = step_of(&TEXT_SIZES, t, 0),
        AppearanceMsg::Density(d) => a.density = d,
        AppearanceMsg::Accent(c) => a.accent = c,
        AppearanceMsg::HighContrast(on) => a.high_contrast = on,
        AppearanceMsg::ReducedMotion(on) => a.reduced_motion = on,
        AppearanceMsg::Start(s) => a.start = s,
        AppearanceMsg::SidebarFolded(on) => a.sidebar_folded = on,
        AppearanceMsg::ZenInRuns(on) => a.zen_in_runs = on,
        AppearanceMsg::RememberWindow(on) => a.remember_window = on,
        AppearanceMsg::Window(w) => {
            if a.remember_window {
                a.window = Some(window_after(a.window, w));
            }
        }
        AppearanceMsg::Defaults => {
            let keep = (a.window, a.last_screen.clone());
            *a = appearance_default();
            (a.window, a.last_screen) = keep;
        }
    }
}

/// Handle a change of a setting: it is stored and saved at once.
pub fn update(state: &mut State, msg: AppearanceMsg) -> Vec<Effect> {
    let before = state.app.appearance.clone();
    changed(&mut state.app.appearance, msg);
    if state.app.appearance == before {
        return Vec::new();
    }
    let save = Effect::Vault(EffectVault::SaveAppSettings(state.app.clone()));
    vec![save]
}
