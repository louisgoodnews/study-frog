//! The lecture chat (TASK-0293): role-badged turns from the teacher, simulated students and the user,
//! the lecture controls, and the composer for questions and comments.
mod rest;
use rest::*;

use eframe::egui::{self, Button, Color32, Key, RichText, TextEdit};
use studyfrog_core::classroom::{ChatTurn, ClassroomSession, Participant};
use studyfrog_core::classroom_ops::participant_name;

use crate::classroom_types::ClassroomMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::{Palette, palette_of, tint};

/// Pushes a classroom message onto the output.
fn send(out: &mut Vec<Msg>, m: ClassroomMsg) {
    out.push(Msg::Classroom(m));
}

/// The chat of the session on screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(session) = state.classroom.session.as_ref() else {
        return;
    };
    let busy = state.classroom.busy;
    ui.horizontal(|ui| {
        ui.label(RichText::new(&session.title).strong());
        let leave = ui
            .add_enabled(!busy, Button::new("Back to setup").small())
            .on_hover_text("Leaves this session. It stays saved in the vault.");
        if leave.clicked() {
            send(out, ClassroomMsg::Leave);
        }
    });
    if let Some(error) = &state.classroom.error {
        ui.label(RichText::new(error).color(palette_of(ui).warning));
    }
    transcript(state, session, ui);
    ui.add_space(6.0);
    controls(session, busy, ui, out);
    ui.add_space(6.0);
    composer(&state.classroom.input, busy, ui, out);
}

/// Draws the scrolling transcript of the lecture with its turns, or a waiting note while the model answers.
fn transcript(state: &State, session: &ClassroomSession, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let height = (ui.available_height() - 170.0).max(160.0);
    egui::ScrollArea::vertical()
        .id_salt("classroom-transcript")
        .max_height(height)
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            if session.turns.is_empty() {
                ui.weak("The lecture has not started. Continue the lecture to hear the teacher.");
            }
            for turn in &session.turns {
                bubble(ui, &pal, session, turn);
            }
            if state.classroom.busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.weak("Waiting for the model…");
                });
            }
        });
}

/// One turn: a badge for the role, the speaker's name and the text.
fn bubble(ui: &mut egui::Ui, pal: &Palette, session: &ClassroomSession, turn: &ChatTurn) {
    let who = session.participants.get(turn.speaker);
    let role = role_style(who, pal);
    let name = who.map_or("Unknown", participant_name);
    egui::Frame::new()
        .fill(role.fill)
        .corner_radius(6)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                badge(ui, &role);
                ui.label(RichText::new(name).small().strong().color(role.color));
            });
            ui.add_space(2.0);
            ui.add(egui::Label::new(&turn.text).wrap());
        });
    ui.add_space(6.0);
}

/// How one kind of speaker looks: the badge text and its accessible name, the colour, the bubble fill.
struct RoleStyle {
    text: &'static str,
    access: &'static str,
    color: Color32,
    fill: Color32,
}
