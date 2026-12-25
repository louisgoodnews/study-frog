//! The settings tab bar, the sections each tab shows, and the screen that draws them.

use super::*;

/// A part of a tab: draws one group of settings.
pub type Section = fn(&State, &mut egui::Ui, &mut Vec<Msg>);

/// The groups of settings on a tab. Adding a setting means adding its section here, to one tab only.
pub fn sections_of(tab: SettingsTab) -> &'static [Section] {
    match tab {
        SettingsTab::Study => &[scheduling, view_tracking, replay],
        SettingsTab::Rehearsal => &[
            crate::view::settings_reading::reading_speed,
            crate::view::run_slow::setting,
            crate::view::settings_rehearsal_fsrs::draw,
        ],
        SettingsTab::Answers => &[answer_comparison, crate::speech_chooser::draw],
        SettingsTab::Data => &[
            crate::view::backup::draw,
            crate::view::trash::draw,
            transfer,
            crate::view::settings_files::draw,
            crate::view::wizard::reopen,
        ],
        SettingsTab::Subjects => &[crate::view::subjects::draw],
        SettingsTab::Diary => &[crate::view::diary::settings::draw],
        SettingsTab::Appearance => &[
            crate::view::settings_appearance::language_section,
            crate::view::settings_appearance::theme_section,
            crate::view::settings_appearance::size_section,
            crate::view::settings_appearance::colours_section,
            crate::view::settings_appearance::startup_section,
            crate::view::settings_appearance::sample_section,
            crate::view::settings_appearance::defaults_section,
        ],
        SettingsTab::General | SettingsTab::Notifications => &[],
    }
}

/// The settings screen: a tab bar and the groups of the chosen tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "settings draw");
    let tab = current_tab(&state.app);
    log_tab_change(&format!("{tab:?}"));
    let title = crate::model::ui_language::label(&state.lang, "shell-burger-settings-title");
    screen_title::headline(ui, title.as_ref());
    ui.add_space(6.0);
    tab_bar(ui, tab, out);
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            spanning_frame(ui, egui::Frame::new(), |ui| {
                for section in sections_of(tab) {
                    // Each group's caption brings the gap between groups (`kit::caption`).
                    section(state, ui, out);
                }
            });
        });
}

/// The tab buttons of the settings, and the Left and Right keys that step between tabs.
fn tab_bar(ui: &mut egui::Ui, current: SettingsTab, out: &mut Vec<Msg>) {
    crate::view::settings_tabs::buttons(ui, current, out);
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    for (key, by) in [(Key::ArrowLeft, -1), (Key::ArrowRight, 1)] {
        // Alt+Left and Alt+Right are Back and Forward in the history, not tab keys.
        if ui.input(|i| i.key_pressed(key) && !i.modifiers.alt) {
            out.push(Msg::SettingsTab(SettingsTabMsg::Step(by)));
        }
    }
}

/// Writes a debug line when the settings tab shown changes, and not on every frame.
fn log_tab_change(name: &str) {
    let mut last = LAST_TAB.lock().unwrap_or_else(|e| e.into_inner());
    if *last != name {
        studyfrog_logging::debug!(tab = %name.to_owned(), "settings tab shown");
        *last = name.to_owned();
    }
}

/// The tab last logged as shown, so the debug line is written when the tab changes only.
static LAST_TAB: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
