//! The create and edit dialog of the homework screen (STORY-0167).

mod actions;
mod fields;

use eframe::egui;

use crate::homework_form::HomeworkForm;
use crate::msg::Msg;
use crate::state::State;
use crate::view::home_hero;

use self::actions::checklist_and_actions;
use self::fields::fields;

/// Draw the dialog for `form`.
pub fn draw(state: &State, form: &HomeworkForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    home_hero::card(ui, |ui| fields(state, form, ui, out));
    home_hero::card(ui, |ui| checklist_and_actions(state, form, ui, out));
}
