//! The Classroom screen (TASK-0293, TASK-0294): the session form until a session is started, then the
//! lecture chat beside the assignments panel. Below the wide breakpoint the panel stacks under the chat.

use crate::classroom_types::{ClassroomMsg, ClassroomSection};
use crate::model::ui_language::{LangState, label};
use crate::theme::{palette_of, style::style_of};
use crate::view::rail;
use eframe::egui::{self, RichText};

use crate::msg::Msg;
use crate::state::State;
use crate::view::gradient_panel;

/// The width from which the chat and the assignments panel sit side by side.
const WIDE: f32 = 720.0;
/// The height of the classroom headline, in points.
const HEADLINE_HEIGHT: f32 = 64.0;

/// Draw the form or the chat, whichever the state calls for, under the gradient headline.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "classroom draw");
    studyfrog_logging::debug!("classroom shown");
    headline(&state.lang, ui);
    ui.add_space(8.0);
    match state.classroom.session {
        None => setup_and_saved(state, ui, out),
        Some(_) => workspace(state, ui, out),
    }
}

/// The screen title on the gradient panel (EPIC-070).
fn headline(lang: &LangState, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(lang, "ui-agent-classroom-headline"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// The rail: the session form, or the saved sessions (as catalogue key pairs).
const SECTIONS: [rail::Item<ClassroomSection>; 2] = [
    (
        ClassroomSection::Setup,
        "ui-agent-classroom-tab-setup",
        "ui-agent-classroom-tab-setup-hint",
    ),
    (
        ClassroomSection::Saved,
        "ui-agent-classroom-tab-saved",
        "ui-agent-classroom-tab-saved-hint",
    ),
];

/// The rail, then the session form or the saved sessions, whichever it selects.
fn setup_and_saved(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (lang, p) = (&state.lang, palette_of(ui));
    let s = style_of(&p);
    ui.horizontal_wrapped(|ui| {
        for &(value, key, tip_key) in &SECTIONS {
            let selected = value == state.classroom.section;
            let text = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let button = egui::Button::new(RichText::new(label(lang, key)).color(text)).fill(fill);
            if ui
                .add(button)
                .on_hover_text(label(lang, tip_key).into_owned())
                .clicked()
            {
                out.push(Msg::Classroom(ClassroomMsg::Section(value)));
            }
        }
    });
    ui.add_space(8.0);
    egui::ScrollArea::vertical()
        .id_salt("classroom-setup")
        .auto_shrink([false, false])
        .show(ui, |ui| match state.classroom.section {
            ClassroomSection::Setup => super::classroom_setup::draw(state, ui, out),
            ClassroomSection::Saved => super::classroom_saved::draw(state, ui, out),
        });
}

/// The chat and the panel side by side when there is room, else one scrolling column.
fn workspace(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if ui.available_width() >= WIDE {
        ui.columns(2, |cols| {
            super::classroom_chat::draw(state, &mut cols[0], out);
            egui::ScrollArea::vertical()
                .id_salt("classroom-tasks")
                .auto_shrink([false, false])
                .show(&mut cols[1], |ui| {
                    super::classroom_tasks::draw(state, ui, out);
                });
        });
    } else {
        egui::ScrollArea::vertical()
            .id_salt("classroom-narrow")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                super::classroom_chat::draw(state, ui, out);
                ui.add_space(12.0);
                super::classroom_tasks::draw(state, ui, out);
            });
    }
}
