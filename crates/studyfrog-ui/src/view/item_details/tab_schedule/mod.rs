//! The Schedule tab of the item details notebook: view, set, modify, and clear a stack's
//! due date and reminder notifications directly within the details view.

mod edit;
mod reminders;
mod status;

use eframe::egui;

use crate::deadline_ui::deadline_of;
use crate::editor::Editor;
use crate::msg::Msg;
use crate::state::State;
use crate::view::date_picker::today_of;

use edit::edit_section;
use reminders::reminders_section;
use status::status_section;

/// Draw the Schedule tab for a stack.
pub fn draw(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    super::item_card(e, ui, |ui| {
        ui.set_width(ui.available_width());
        let dl = deadline_of(&state.planner.sessions, e.uid);
        let today = today_of(state);

        status_section(ui, dl, today);
        ui.add_space(8.0);
        edit_section(state, e, ui, dl, today, out);
        if let Some(session) = dl {
            ui.add_space(8.0);
            reminders_section(e, ui, session, out);
        }
    });
}
