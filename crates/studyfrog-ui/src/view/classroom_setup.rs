//! The form that starts a classroom session: title, sources, model, simulated students.

use eframe::egui::{self, Button, ComboBox, RichText, Slider, TextEdit};
use studyfrog_agent::lecture_student::PRESET_PERSONAS;

use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::{MAX_STUDENTS, chosen_provider};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::home_hero;

mod sources;
use sources::sources;
use studyfrog_agent::provider::is_local;

/// Pushes a classroom message onto the output.
fn send(out: &mut Vec<Msg>, m: ClassroomMsg) {
    out.push(Msg::Classroom(m));
}

/// The session form.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let c = &state.classroom;
    let pal = palette_of(ui);
    home_hero::card(ui, |ui| {
        ui.label(RichText::new("New classroom session").strong());
        ui.add_space(6.0);
        title_row(ui, &c.title, out);
        ui.add_space(8.0);
        ui.label(RichText::new("Teach from").small().strong());
        sources(state, ui, out);
        ui.add_space(8.0);
        model_row(state, ui, out);
        ui.add_space(8.0);
        students_row(state, ui, out);
        ui.add_space(12.0);
        let start = ui
            .add_enabled(!c.busy, Button::new("Start session"))
            .on_hover_text(
                "Creates the session. No model is called until you continue the lecture.",
            );
        if start.clicked() {
            send(out, ClassroomMsg::Start);
        }
        if let Some(error) = &c.error {
            ui.add_space(6.0);
            ui.label(RichText::new(error).color(pal.warning));
        }
    });
}

/// Draws the row with the session title field and sends any change to it.
fn title_row(ui: &mut egui::Ui, title: &str, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label("Title");
        let mut text = title.to_owned();
        let resp = ui.add(
            TextEdit::singleline(&mut text)
                .hint_text("Classroom")
                .desired_width(260.0),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Session title")
        });
        if resp.changed() {
            send(out, ClassroomMsg::Title(text));
        }
    });
}

/// Draws the model drop-down for the session, or a hint to connect a model when none is connected.
fn model_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let providers = &state.agent.connections.providers;
    if providers.is_empty() {
        ui.weak("Connect a model in Assistant first.");
        return;
    }
    let current = chosen_provider(state).ok();
    let shown = current
        .as_ref()
        .map_or_else(String::new, |p| p.name.clone());
    ui.horizontal(|ui| {
        ui.label("Model");
        let combo = ComboBox::from_id_salt("classroom-model")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for p in providers {
                    let kind = if is_local(p) { "local" } else { "remote" };
                    let label = format!("{} ({kind}, {})", p.name, p.model);
                    let selected = current.as_ref().is_some_and(|c| c.name == p.name);
                    if ui
                        .selectable_label(selected, label)
                        .on_hover_text("Uses this model for the session.")
                        .clicked()
                    {
                        send(out, ClassroomMsg::ChooseProvider(p.name.clone()));
                    }
                }
            });
        combo
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Model"));
    });
}

/// Draws the slider for the number of simulated students and sends any change to it.
fn students_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut n = state.classroom.students.min(MAX_STUDENTS);
    let slider = ui.add(Slider::new(&mut n, 0..=MAX_STUDENTS).text("Simulated students"));
    if slider.changed() {
        send(out, ClassroomMsg::Students(n));
    }
    let names: Vec<&str> = PRESET_PERSONAS.iter().take(n).map(|p| p.name).collect();
    let weak = palette_of(ui).text_weak;
    let line = if names.is_empty() {
        "No simulated students: the teacher and you only.".to_owned()
    } else {
        format!("Personas: {}", names.join(", "))
    };
    ui.label(RichText::new(line).small().color(weak));
}
