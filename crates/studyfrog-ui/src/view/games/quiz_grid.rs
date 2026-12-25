//! Category Quiz Grid board and debrief view (`EPIC-079`).

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::quiz_grid::{
    CellStatus, QuizGridSession, is_grid_complete, quiz_grid_debrief,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::games::{ui_text, ui_text_args};
use crate::view::kit;

use super::modes::{debrief_actions, header_with_close};

/// Pushes a phase-two game message onto the output.
fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draw the Category Quiz Grid board and debrief.
pub(super) fn draw_quiz_grid(s: &QuizGridSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close(&ui_text("games-quiz-title"), ui, out);
    let pts = s.points.to_string();
    ui.label(
        RichText::new(ui_text_args("games-quiz-points", &[("points", &pts)])).color(p.text_weak),
    );
    ui.add_space(6.0);

    if is_grid_complete(s) {
        let d = quiz_grid_debrief(s);
        let pct = d.accuracy_pct.to_string();
        let won = d.won.to_string();
        let missed = d.missed.to_string();
        let points = d.points.to_string();
        let due = d.due_or_weak_count.to_string();
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, ui_text("games-quiz-complete"), Tier::Heading).strong());
            ui.label(ui_text_args(
                "games-quiz-debrief",
                &[
                    ("pct", &pct),
                    ("won", &won),
                    ("missed", &missed),
                    ("points", &points),
                    ("due", &due),
                ],
            ));
            debrief_actions(&d.missed_uids, ui, out);
        });
        return;
    }

    if let Some(idx) = s.active_cell
        && let Some(cell) = s.cells.get(idx)
    {
        let tier = cell.tier.to_string();
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(ui_text_args(
                    "games-quiz-cell-header",
                    &[("category", &cell.category), ("tier", &tier)],
                ))
                .color(p.text_weak),
            );
            ui.label(text(ui, &cell.prompt, Tier::Heading).strong());
            ui.add_space(6.0);
            if s.revealed {
                ui.separator();
                ui.label(&cell.answer);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if kit::primary_button(ui, &ui_text("games-correct"))
                        .on_hover_text(ui_text("games-quiz-correct-hint"))
                        .clicked()
                    {
                        send(out, Phase2Msg::QuizAnswer(true));
                    }
                    if kit::quiet_button(ui, &ui_text("games-missed"))
                        .on_hover_text(ui_text("games-quiz-missed-hint"))
                        .clicked()
                    {
                        send(out, Phase2Msg::QuizAnswer(false));
                    }
                });
            } else if kit::primary_button(ui, &ui_text("games-show-answer"))
                .on_hover_text(ui_text("games-quiz-reveal-hint"))
                .clicked()
            {
                send(out, Phase2Msg::QuizReveal);
            }
        });
        return;
    }

    let open_tip = ui_text("games-quiz-open-hint");
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            for (idx, cell) in s.cells.iter().enumerate() {
                let tier = cell.tier.to_string();
                let label = match cell.status {
                    CellStatus::Open => format!("{} ({})", cell.category, cell.tier),
                    CellStatus::Won => ui_text_args("games-quiz-cell-won", &[("tier", &tier)]),
                    CellStatus::Missed => {
                        ui_text_args("games-quiz-cell-missed", &[("tier", &tier)])
                    }
                };
                if ui
                    .add_enabled(cell.status == CellStatus::Open, egui::Button::new(label))
                    .on_hover_text(&open_tip)
                    .clicked()
                {
                    send(out, Phase2Msg::QuizPick(idx));
                }
            }
        });
    });
}
