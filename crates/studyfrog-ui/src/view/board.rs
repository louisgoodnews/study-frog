//! The kanban board: columns side by side with WIP counts, draggable cards, and button
//! alternatives to every drag so the board works from the keyboard and with a screen reader.
mod rest;
use rest::*;

mod card_parts;
use self::card_parts::{card_buttons, card_editor};
use eframe::egui::{self, CornerRadius, Frame, Id, Margin, RichText, Stroke};
use studyfrog_board::model::{Card, Column, over_limit};
use studyfrog_core::uid::Uid;

use crate::kanban::{BoardMsg, CardEdit};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::CARD_RADIUS;
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, home_hero, kit};

/// The smallest height of a board column, in points.
const MIN_COLUMN_HEIGHT: f32 = 320.0;
/// The height of the board headline, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// Pushes a board message onto the output.
fn send(out: &mut Vec<Msg>, m: BoardMsg) {
    out.push(Msg::Board(m));
}

/// Headline, controls, the columns, and the card editor when a card is open.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "board draw");
    studyfrog_logging::debug!(view = %"board", "board view shown");
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new("Board")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
    ui.add_space(4.0);
    let k = &state.kanban;
    let Some(board) = &k.board else {
        ui.label("Loading the board…");
        return;
    };
    ui.horizontal(|ui| {
        let mut force = k.force;
        if ui
            .checkbox(&mut force, "Allow exceeding WIP limits")
            .changed()
        {
            send(out, BoardMsg::Force(force));
        }
    });
    ui.horizontal(|ui| {
        let label = ui.label("New card title");
        let mut title = k.new_title.clone();
        // The button must stay on screen: the field takes what is left of the row.
        let room = (ui.available_width() - 110.0).max(120.0);
        let field = egui::TextEdit::singleline(&mut title)
            .hint_text("added to the first column")
            .desired_width(room);
        ui.add(field).labelled_by(label.id);
        if title != k.new_title {
            send(out, BoardMsg::NewTitle(title));
        }
        if kit::primary_button(ui, "Add card")
            .on_hover_text("Adds a card.")
            .clicked()
        {
            send(out, BoardMsg::Add);
        }
    });
    if let Some(edit) = &k.edit {
        card_editor(state, edit, ui, out);
    }
    if board.columns.is_empty() {
        return;
    }
    // Every column gets an equal share of the width there is (less the scroll bar's room), so none runs off the edge.
    let n = board.columns.len() as f32;
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - 16.0 - gap * (n - 1.0)) / n).max(160.0);
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for col in &board.columns {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(width);
                            column(state, col, ui, out);
                        },
                    );
                }
            });
        });
}
