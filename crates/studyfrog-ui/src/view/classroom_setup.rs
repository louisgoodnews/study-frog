//! The form that starts a classroom session: title, sources, model, simulated students.

use eframe::egui::{self, Button, ComboBox, RichText, Slider, TextEdit};
use studyfrog_agent::lecture_student::PRESET_PERSONAS;

use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::{MAX_STUDENTS, chosen_provider};
use crate::model::ui_language::{LangState, label as tr, label_args as tr_args};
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
    let (c, lang, pal) = (&state.classroom, &state.lang, palette_of(ui));
    home_hero::card(ui, |ui| {
        ui.label(RichText::new(tr(lang, "ui-agent-classroom-setup-heading")).strong());
        ui.add_space(6.0);
        title_row(lang, ui, &c.title, out);
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr(lang, "ui-agent-classroom-setup-teach-from"))
                .small()
                .strong(),
        );
        sources(state, ui, out);
        ui.add_space(8.0);
        model_row(state, ui, out);
        ui.add_space(8.0);
        students_row(state, ui, out);
        ui.add_space(12.0);
        let start = ui
            .add_enabled(
                !c.busy,
                Button::new(tr(lang, "ui-agent-classroom-setup-start").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-classroom-setup-start-hint").into_owned());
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
fn title_row(lang: &LangState, ui: &mut egui::Ui, title: &str, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(tr(lang, "ui-agent-classroom-setup-title"));
        let mut text = title.to_owned();
        let resp = ui.add(
            TextEdit::singleline(&mut text)
                .hint_text(tr(lang, "ui-agent-classroom-headline").into_owned())
                .desired_width(260.0),
        );
        let a11y = tr(lang, "ui-agent-classroom-setup-title-a11y");
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, a11y.as_ref()));
        if resp.changed() {
            send(out, ClassroomMsg::Title(text));
        }
    });
}

/// Draws the model drop-down for the session, or a hint to connect a model when none is connected.
fn model_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (providers, lang) = (&state.agent.connections.providers, &state.lang);
    if providers.is_empty() {
        ui.weak(tr(lang, "ui-agent-classroom-setup-no-model"));
        return;
    }
    let current = chosen_provider(state).ok();
    let shown = current
        .as_ref()
        .map_or_else(String::new, |p| p.name.clone());
    let model_lbl = tr(lang, "ui-agent-new-conn-model");
    ui.horizontal(|ui| {
        ui.label(model_lbl.as_ref());
        let hint = tr(lang, "ui-agent-classroom-setup-model-hint");
        let combo = ComboBox::from_id_salt("classroom-model")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for p in providers {
                    let kind_key = if is_local(p) {
                        "ui-agent-classroom-setup-local"
                    } else {
                        "ui-agent-classroom-setup-remote"
                    };
                    let item = tr_args(
                        lang,
                        "ui-agent-classroom-setup-model-item",
                        &[
                            ("name", &p.name),
                            ("kind", &tr(lang, kind_key)),
                            ("model", &p.model),
                        ],
                    );
                    let selected = current.as_ref().is_some_and(|c| c.name == p.name);
                    if ui
                        .selectable_label(selected, item)
                        .on_hover_text(hint.as_ref())
                        .clicked()
                    {
                        send(out, ClassroomMsg::ChooseProvider(p.name.clone()));
                    }
                }
            });
        combo.response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ComboBox, true, model_lbl.as_ref())
        });
    });
}

/// Draws the slider for the number of simulated students and sends any change to it.
fn students_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let mut n = state.classroom.students.min(MAX_STUDENTS);
    let slider = ui.add(
        Slider::new(&mut n, 0..=MAX_STUDENTS)
            .text(tr(lang, "ui-agent-classroom-setup-students").into_owned()),
    );
    if slider.changed() {
        send(out, ClassroomMsg::Students(n));
    }
    let names: Vec<&str> = PRESET_PERSONAS.iter().take(n).map(|p| p.name).collect();
    let weak = palette_of(ui).text_weak;
    let line = if names.is_empty() {
        tr(lang, "ui-agent-classroom-setup-no-students").into_owned()
    } else {
        tr_args(
            lang,
            "ui-agent-classroom-setup-personas",
            &[("names", &names.join(", "))],
        )
    };
    ui.label(RichText::new(line).small().color(weak));
}
