//! Survival, Sequence, and Quiz Grid game views (`EPIC-079`).

use eframe::egui::{self, RichText};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::sequence::{SequenceSession, sequence_debrief};
use studyfrog_rehearsal::survival::{
    SurvivalOutcome, SurvivalSession, current_survival_item, survival_debrief,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

pub(super) fn header_with_close(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(text(ui, title, Tier::Heading).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if kit::quiet_button(ui, "Close")
                .on_hover_text("Returns to rehearsal setup.")
                .clicked()
            {
                send(out, Phase2Msg::Close);
            }
        });
    });
    ui.add_space(6.0);
}

pub(super) fn debrief_actions(missed: &[Uid], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if !missed.is_empty()
            && kit::primary_button(ui, &format!("Drill missed items ({})", missed.len()))
                .on_hover_text("Starts a targeted PracticeOnly Flip drill for missed items.")
                .clicked()
        {
            send(out, Phase2Msg::DrillMissed(missed.to_vec()));
        }
        if kit::quiet_button(ui, "Back to setup")
            .on_hover_text("Returns to rehearsal setup.")
            .clicked()
        {
            send(out, Phase2Msg::Close);
        }
    });
}

/// Draw the 3-heart Survival run and debrief.
pub(super) fn draw_survival(s: &SurvivalSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close("Survival (3 Hearts)", ui, out);
    ui.label(
        RichText::new(format!(
            "Hearts: {}  -  Streak: {}  -  Best: {}",
            s.hearts, s.streak, s.best_streak
        ))
        .color(p.text_weak),
    );
    ui.add_space(6.0);

    let Some(item) = current_survival_item(s) else {
        let d = survival_debrief(s);
        let headline = match s.outcome {
            SurvivalOutcome::Cleared => "Survival cleared",
            _ => "Out of hearts",
        };
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, headline, Tier::Heading).strong());
            ui.label(format!(
                "Accuracy: {}% ({} answered)  -  Best streak: {}  -  Due/weak items: {}",
                d.accuracy_pct, d.answered, d.best_streak, d.due_or_weak_count
            ));
            debrief_actions(&d.missed_uids, ui, out);
        });
        return;
    };

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text(ui, &item.prompt, Tier::Heading).strong());
        ui.add_space(6.0);
        if s.revealed {
            ui.separator();
            ui.label(&item.answer);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if kit::primary_button(ui, "Correct")
                    .on_hover_text("Keeps your streak alive.")
                    .clicked()
                {
                    send(out, Phase2Msg::SurvivalRate(true));
                }
                if kit::quiet_button(ui, "Missed (-1 heart)")
                    .on_hover_text("Costs 1 heart and marks item for post-run drill.")
                    .clicked()
                {
                    send(out, Phase2Msg::SurvivalRate(false));
                }
            });
        } else if kit::primary_button(ui, "Show answer")
            .on_hover_text("Reveals the answer to check your recall.")
            .clicked()
        {
            send(out, Phase2Msg::SurvivalReveal);
        }
    });
}

/// Draw the Sequence ordering game and debrief.
pub(super) fn draw_sequence(s: &SequenceSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close("Sequence Order", ui, out);
    ui.label(RichText::new(format!("Moves: {}", s.moves)).color(p.text_weak));
    ui.add_space(6.0);

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let len = s.current.len();
        for (i, step) in s.current.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("{}. {}", i + 1, step.label));
                if !s.submitted {
                    if i > 0
                        && kit::quiet_button(ui, "Up")
                            .on_hover_text("Moves this step one slot earlier.")
                            .clicked()
                    {
                        send(out, Phase2Msg::SequenceSwap(i, i - 1));
                    }
                    if i + 1 < len
                        && kit::quiet_button(ui, "Down")
                            .on_hover_text("Moves this step one slot later.")
                            .clicked()
                    {
                        send(out, Phase2Msg::SequenceSwap(i, i + 1));
                    }
                } else {
                    let ok = step.target_pos == i;
                    let note = if ok { "OK" } else { "Out of order" };
                    ui.label(RichText::new(note).color(if ok { p.success } else { p.warning }));
                }
            });
        }
        if !s.submitted {
            ui.add_space(8.0);
            if kit::primary_button(ui, "Check order")
                .on_hover_text("Grades your sequence arrangement.")
                .clicked()
            {
                send(out, Phase2Msg::SequenceSubmit);
            }
        } else {
            let d = sequence_debrief(s);
            ui.add_space(6.0);
            ui.label(format!(
                "Exact positions: {}/{} ({}%)",
                d.exact_matches, d.total, d.accuracy_pct
            ));
            debrief_actions(&d.missed_uids, ui, out);
        }
    });
}
