//! The Theme group of the appearance settings, with the theme choice shared with the profile menu.

use super::*;
use crate::model::ui_language::label;

/// Dark, light or the system's: shared by the settings and the profile menu.
pub(crate) fn theme_choice(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let dark = label(lang, "ui-settings-app-theme-dark");
    let light = label(lang, "ui-settings-app-theme-light");
    let system = label(lang, "ui-settings-app-theme-system");
    let options = [
        (ThemeChoice::Dark, dark.as_ref()),
        (ThemeChoice::Light, light.as_ref()),
        (ThemeChoice::System, system.as_ref()),
    ];
    let name = label(lang, "ui-settings-app-theme");
    if let Some(t) = choice(ui, &name, state.app.appearance.theme, &options) {
        send(out, AppearanceMsg::Theme(t));
    }
}

/// The Theme group: the theme choice and a note about following the system.
pub(crate) fn theme_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let title = label(lang, "ui-settings-app-theme");
    group(ui, &title, |ui| {
        theme_choice(state, ui, out);
        ui.weak(label(lang, "ui-settings-app-theme-note"));
    });
}
