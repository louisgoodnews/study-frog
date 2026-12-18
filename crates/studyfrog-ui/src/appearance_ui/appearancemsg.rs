use super::*;

/// What the user did in the appearance settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceMsg {
    /// Dark, light or the system's theme.
    Theme(ThemeChoice),
    /// The interface size in percent.
    Zoom(u16),
    /// One step larger (`1`) or smaller (`-1`).
    ZoomStep(i8),
    /// Back to 100 percent.
    ZoomReset,
    /// The text size in percent.
    Text(u16),
    /// The density.
    Density(Density),
    /// The accent colour.
    Accent(Accent),
    /// Higher contrast on or off.
    HighContrast(bool),
    /// Animations off or on.
    ReducedMotion(bool),
    /// The screen to open first.
    Start(StartScreen),
    /// The sidebar starts folded or shown.
    SidebarFolded(bool),
    /// Zen mode by itself during runs, or not.
    ZenInRuns(bool),
    /// Remember the window's size and place, or not.
    RememberWindow(bool),
    /// The window is now like this (from the shell, once it has stayed so for a moment).
    Window(WindowState),
    /// Every setting back to its default.
    Defaults,
}

/// Screens that can be opened first and are remembered as the last one, with their words in `app.toml`.
pub(in super::super) const SCREENS: [(Screen, &str); 17] = [
    (Screen::Home, "home"),
    (Screen::Library, "library"),
    (Screen::Calendar, "calendar"),
    (Screen::Homework, "homework"),
    (Screen::Board, "board"),
    (Screen::Achievements, "achievements"),
    (Screen::Reports, "reports"),
    (Screen::Diary, "diary"),
    (Screen::Agent, "assistant"),
    (Screen::Prompts, "prompts"),
    (Screen::Graph, "graph"),
    (Screen::Rehearse, "rehearse"),
    (Screen::Settings, "settings"),
    (Screen::Help, "help"),
    (Screen::Canvas, "canvas"),
    (Screen::Match, "match"),
    (Screen::Classroom, "classroom"),
];

/// Returns the stored key of a screen, or none for a screen that is not stored.
pub(in super::super) fn screen_key(s: Screen) -> Option<&'static str> {
    SCREENS.iter().find(|(x, _)| *x == s).map(|(_, k)| *k)
}

/// The screen a vault opens on, by the setting.
pub fn start_screen(a: &Appearance) -> Screen {
    match a.start {
        StartScreen::Home => Screen::Home,
        StartScreen::Library => Screen::Library,
        StartScreen::Last => a
            .last_screen
            .as_deref()
            .and_then(|k| SCREENS.iter().find(|(_, key)| *key == k))
            .map_or(Screen::Home, |(s, _)| *s),
    }
}

/// Go to the start screen after a vault opened (it opens on Home, so only another one needs a step).
pub fn go_start(state: &mut State) -> Vec<Effect> {
    match start_screen(&state.app.appearance) {
        Screen::Home => Vec::new(),
        other => crate::nav::navigate_in_place(state, other),
    }
}

/// The sidebar's state at start-up, from the saved setting.
pub fn on_start(state: &mut State) {
    state.chrome.sidebar_hidden = state.app.appearance.sidebar_folded;
}

/// Keep the last screen for the next start when that is what the user asked for.
pub fn remember_screen(state: &mut State) -> Vec<Effect> {
    let a = &state.app.appearance;
    let key =
        screen_key(state.screen).filter(|_| a.start == StartScreen::Last && state.vault.is_some());
    match key {
        Some(k) if a.last_screen.as_deref() != Some(k) => {
            state.app.appearance.last_screen = Some(k.to_owned());
            let save = Effect::Vault(EffectVault::SaveAppSettings(state.app.clone()));
            vec![save]
        }
        _ => Vec::new(),
    }
}

/// Whether `now` is a window worth saving: remembering is on and it differs from what is saved.
pub fn wants_window(a: &Appearance, now: WindowState) -> bool {
    a.remember_window && Some(window_after(a.window, now)) != a.window
}

/// Returns the window state to store after a change, keeping the size and place from before when the window is maximised.
pub(in super::super) fn window_after(old: Option<WindowState>, new: WindowState) -> WindowState {
    // A maximised window's size is the screen's: keep the size and place the window had before.
    match (new.maximized, old) {
        (true, Some(before)) => WindowState {
            maximized: true,
            ..before
        },
        _ => new,
    }
}
