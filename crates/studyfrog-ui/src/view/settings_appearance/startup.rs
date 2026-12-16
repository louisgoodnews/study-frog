//! The Start-up and window group of the appearance settings.

use super::*;

/// The Start-up and window group: the start screen, the sidebar, zen mode and remembering the window.
pub(crate) fn startup_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.app.appearance;
    group(ui, "Start-up and window", |ui| {
        ui.label("Open this screen first");
        let options = [
            (StartScreen::Home, "Home"),
            (StartScreen::Library, "Library"),
            (StartScreen::Last, "The screen I used last"),
        ];
        if let Some(s) = choice(ui, "Start screen", a.start, &options) {
            send(out, AppearanceMsg::Start(s));
        }
        ui.add_space(6.0);
        let mut folded = a.sidebar_folded;
        if ui
            .checkbox(&mut folded, "Start with the sidebar folded away")
            .changed()
        {
            send(out, AppearanceMsg::SidebarFolded(folded));
        }
        let mut zen = a.zen_in_runs;
        if ui
            .checkbox(&mut zen, "Zen mode during rehearsal and exam runs")
            .changed()
        {
            send(out, AppearanceMsg::ZenInRuns(zen));
        }
        let mut remember = a.remember_window;
        if ui
            .checkbox(&mut remember, "Remember the window's size and place")
            .changed()
        {
            send(out, AppearanceMsg::RememberWindow(remember));
        }
        ui.weak(
            "Some desktops do not tell the place of a window; then only its size is remembered.",
        );
    });
}
