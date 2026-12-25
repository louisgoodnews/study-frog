//! The Start-up and window group of the appearance settings.

use super::*;
use crate::model::ui_language::label;

/// The Start-up and window group: the start screen, the sidebar, zen mode and remembering the window.
pub(crate) fn startup_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.app.appearance;
    let lang = &state.lang;
    let title = label(lang, "ui-settings-app-startup-title");
    group(ui, &title, |ui| {
        ui.label(label(lang, "ui-settings-app-startup-first"));
        let home = label(lang, "ui-settings-app-startup-home");
        let library = label(lang, "ui-settings-app-startup-library");
        let last = label(lang, "ui-settings-app-startup-last");
        let options = [
            (StartScreen::Home, home.as_ref()),
            (StartScreen::Library, library.as_ref()),
            (StartScreen::Last, last.as_ref()),
        ];
        let name = label(lang, "ui-settings-app-startup-screen-a11y");
        if let Some(s) = choice(ui, &name, a.start, &options) {
            send(out, AppearanceMsg::Start(s));
        }
        ui.add_space(6.0);
        let mut folded = a.sidebar_folded;
        if ui
            .checkbox(&mut folded, label(lang, "ui-settings-app-startup-sidebar"))
            .changed()
        {
            send(out, AppearanceMsg::SidebarFolded(folded));
        }
        let mut zen = a.zen_in_runs;
        if ui
            .checkbox(&mut zen, label(lang, "ui-settings-app-startup-zen"))
            .changed()
        {
            send(out, AppearanceMsg::ZenInRuns(zen));
        }
        let mut remember = a.remember_window;
        if ui
            .checkbox(
                &mut remember,
                label(lang, "ui-settings-app-startup-remember"),
            )
            .changed()
        {
            send(out, AppearanceMsg::RememberWindow(remember));
        }
        ui.weak(label(lang, "ui-settings-app-startup-remember-note"));
    });
}
