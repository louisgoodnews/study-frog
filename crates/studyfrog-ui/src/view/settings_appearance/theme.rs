//! The Theme group of the appearance settings, with the theme choice shared with the profile menu.

use super::*;

/// Dark, light or the system's: shared by the settings and the profile menu.
pub(crate) fn theme_choice(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let options = [
        (ThemeChoice::Dark, "Dark"),
        (ThemeChoice::Light, "Light"),
        (ThemeChoice::System, "Follow system"),
    ];
    if let Some(t) = choice(ui, "Theme", state.app.appearance.theme, &options) {
        send(out, AppearanceMsg::Theme(t));
    }
}

/// The Theme group: the theme choice and a note about following the system.
pub(crate) fn theme_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    group(ui, "Theme", |ui| {
        theme_choice(state, ui, out);
        ui.weak("Follow system uses the theme of your desktop and changes with it while StudyFrog is open.");
    });
}
