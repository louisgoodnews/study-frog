//! Category Quiz Grid board and debrief view (`EPIC-079`).

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::quiz_grid::{
    CellStatus, QuizGridSession, is_grid_complete, quiz_grid_debrief,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

use super::modes::{debrief_actions, header_with_close};

/// Pushes a phase-two game message onto the output.
fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draw the Category Quiz Grid board and debrief.
pub(super) fn draw_quiz_grid(s: &QuizGridSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close("Quiz Grid", ui, out);
    ui.label(RichText::new(format!("Points: {}", s.points)).color(p.text_weak));
    ui.add_space(6.0);

    if is_grid_complete(s) {
        let d = quiz_grid_debrief(s);
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, "Quiz Grid complete", Tier::Heading).strong());
            ui.label(format!(
                "Accuracy: {}% ({} won, {} missed)  -  Points: {}  -  Due/weak items: {}",
                d.accuracy_pct, d.won, d.missed, d.points, d.due_or_weak_count
            ));
            debrief_actions(&d.missed_uids, ui, out);
        });
        return;
    }

    if let Some(idx) = s.active_cell
        && let Some(cell) = s.cells.get(idx)
    {
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!("{} - {} pts", cell.category, cell.tier)).color(p.text_weak),
            );
            ui.label(text(ui, &cell.prompt, Tier::Heading).strong());
            ui.add_space(6.0);
            if s.revealed {
                ui.separator();
                ui.label(&cell.answer);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if kit::primary_button(ui, "Correct")
                        .on_hover_text("Awards points for this cell.")
                        .clicked()
                    {
                        send(out, Phase2Msg::QuizAnswer(true));
                    }
                    if kit::quiet_button(ui, "Missed")
                        .on_hover_text("Marks this cell for post-round drill.")
                        .clicked()
                    {
                        send(out, Phase2Msg::QuizAnswer(false));
                    }
                });
            } else if kit::primary_button(ui, "Show answer")
                .on_hover_text("Reveals the reference answer.")
                .clicked()
            {
                send(out, Phase2Msg::QuizReveal);
            }
        });
        return;
    }

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            for (idx, cell) in s.cells.iter().enumerate() {
                let label = match cell.status {
                    CellStatus::Open => format!("{} ({})", cell.category, cell.tier),
                    CellStatus::Won => format!("{} [Won]", cell.tier),
                    CellStatus::Missed => format!("{} [Missed]", cell.tier),
                };
                if ui
                    .add_enabled(cell.status == CellStatus::Open, egui::Button::new(label))
                    .on_hover_text("Opens this Quiz Grid challenge.")
                    .clicked()
                {
                    send(out, Phase2Msg::QuizPick(idx));
                }
            }
        });
    });
}
