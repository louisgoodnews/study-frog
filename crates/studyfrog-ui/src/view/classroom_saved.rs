//! The saved-sessions browser under the session form (TASK-0295): one row per session with its
//! title, topic, date and counts, and the resume, export and confirmed delete actions.
mod rest;
use rest::*;

use eframe::egui::{self, Button, RichText};
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_core::classroom::{SourceKind, SourceRef};
use studyfrog_service::classroom_material::pdf_source_uid;

use crate::classroom_types::{ClassroomMsg, SavedMsg, SavedSession};
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::home_hero;

/// The length of a day in milliseconds.
const DAY_MS: i64 = 86_400_000;

/// Pushes a saved classroom message onto the output.
fn send(out: &mut Vec<Msg>, m: SavedMsg) {
    out.push(Msg::Classroom(ClassroomMsg::Saved(m)));
}

/// The list of saved sessions, or a line saying there are none yet.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (c, lang) = (&state.classroom, &state.lang);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(label(lang, "ui-agent-classroom-tab-saved")).strong());
        ui.add_space(6.0);
        if c.saved.is_empty() {
            ui.weak(label(lang, "ui-agent-classroom-saved-empty"));
        }
        for session in &c.saved {
            row(state, session, ui, out);
            ui.separator();
        }
        if let Some(notice) = &c.saved_notice {
            ui.label(RichText::new(notice).small());
        }
    });
}

/// Draws one saved classroom session as a row with its resume and delete controls.
fn row(state: &State, s: &SavedSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (c, lang) = (&state.classroom, &state.lang);
    ui.label(RichText::new(&s.title).strong());
    let topic = topic_of(state, &s.sources);
    ui.label(label_args(
        lang,
        "ui-agent-classroom-saved-topic",
        &[("topic", &topic)],
    ));
    ui.label(
        RichText::new(meta_line(lang, s))
            .small()
            .color(palette_of(ui).text_weak),
    );
    ui.set_width(ui.available_width());
    ui.horizontal_wrapped(|ui| {
        let resume = ui
            .add_enabled(
                !c.busy,
                Button::new(label(lang, "ui-agent-classroom-saved-resume").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-classroom-saved-resume-hint").into_owned());
        resume.widget_info(|| access(&resume_label(lang, &s.title)));
        if resume.clicked() {
            send(out, SavedMsg::Resume(s.id));
        }
        let export = ui
            .add(Button::new(
                label(lang, "ui-agent-classroom-saved-export").into_owned(),
            ))
            .on_hover_text(label(lang, "ui-agent-classroom-saved-export-hint").into_owned());
        export.widget_info(|| {
            access(&label_args(
                lang,
                "ui-agent-classroom-saved-export-a11y",
                &[("title", &s.title)],
            ))
        });
        if export.clicked() {
            send(out, SavedMsg::Export(s.id));
        }
        if c.confirm_delete == Some(s.id) {
            confirm(lang, ui, out);
        } else {
            let delete = ui
                .add(Button::new(
                    label(lang, "ui-agent-classroom-saved-delete").into_owned(),
                ))
                .on_hover_text(label(lang, "ui-agent-classroom-saved-delete-hint").into_owned());
            delete.widget_info(|| {
                access(&label_args(
                    lang,
                    "ui-agent-classroom-saved-delete-a11y",
                    &[("title", &s.title)],
                ))
            });
            if delete.clicked() {
                send(out, SavedMsg::AskDelete(s.id));
            }
        }
    });
}
