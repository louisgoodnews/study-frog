//! Initial Learning (`Encode`) -> `RetrievalGate` view (`EPIC-080`).

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::encode_gate::{
    EncodeGateSession, EncodePhase, ScaffoldKind, current_encode_item,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

fn scaffold_label(kind: ScaffoldKind) -> &'static str {
    match kind {
        ScaffoldKind::WorkedCue => "Worked cue",
        ScaffoldKind::ElaborativePrompt => "Self-explanation prompt",
        ScaffoldKind::ConceptChunk => "Concept chunk",
    }
}

/// Draw the Initial Learning (`Encode`) flow and debrief.
pub(super) fn draw(s: &EncodeGateSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.label(text(ui, "Initial Learning (PracticeOnly)", Tier::Heading).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if kit::quiet_button(ui, "Skip to Active Recall")
                .on_hover_text("Closes Initial Learning immediately so you stay in control.")
                .clicked()
            {
                send(out, Phase2Msg::EncodeSkip);
            }
        });
    });
    ui.add_space(6.0);

    let Some(item) = current_encode_item(s) else {
        draw_debrief(s, ui, out);
        return;
    };

    ui.label(
        RichText::new(format!(
            "Item {} of {} - {}",
            s.index + 1,
            s.items.len(),
            scaffold_label(item.scaffold)
        ))
        .color(p.text_weak),
    );
    ui.add_space(6.0);

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text(ui, &item.title, Tier::Heading).strong());
        ui.add_space(4.0);
        ui.label(&item.prompt);
        ui.add_space(6.0);
        match s.phase {
            EncodePhase::Scaffold => {
                ui.label(RichText::new(&item.hint).color(p.accent));
                ui.add_space(6.0);
                if s.revealed {
                    ui.separator();
                    ui.label(&item.answer);
                } else if kit::quiet_button(ui, "Preview full answer")
                    .on_hover_text("Shows the full reference explanation before testing recall.")
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeReveal);
                }
                ui.add_space(8.0);
                if kit::primary_button(ui, "Test recall at gate")
                    .on_hover_text("Hides the scaffold and checks unassisted recall.")
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeProceed);
                }
            }
            EncodePhase::RetrievalGate => {
                ui.label(
                    RichText::new("Retrieval gate: recall the answer without the scaffold.")
                        .color(p.text_weak),
                );
                ui.add_space(6.0);
                if s.revealed {
                    ui.separator();
                    ui.label(&item.answer);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if kit::primary_button(ui, "Recalled")
                            .on_hover_text("Marks this item as recalled at the gate.")
                            .clicked()
                        {
                            send(out, Phase2Msg::EncodeSubmit(true));
                        }
                        if kit::quiet_button(ui, "Missed")
                            .on_hover_text("Queues this item for targeted follow-up drill.")
                            .clicked()
                        {
                            send(out, Phase2Msg::EncodeSubmit(false));
                        }
                    });
                } else if kit::primary_button(ui, "Reveal answer")
                    .on_hover_text("Checks your recalled answer against the reference.")
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeReveal);
                }
            }
            EncodePhase::Passed | EncodePhase::Skipped => {}
        }
    });
}

fn draw_debrief(s: &EncodeGateSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let total = s.items.len();
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text(ui, "Initial Learning complete", Tier::Heading).strong());
        ui.add_space(4.0);
        ui.label(format!(
            "Passed retrieval gate: {} / {} ({} missed, zero FSRS pollution).",
            s.recalled_count,
            total,
            s.missed_uids.len()
        ));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if !s.missed_uids.is_empty()
                && kit::primary_button(ui, &format!("Drill missed items ({})", s.missed_uids.len()))
                    .on_hover_text("Starts a targeted PracticeOnly drill on missed items.")
                    .clicked()
            {
                send(out, Phase2Msg::DrillMissed(s.missed_uids.clone()));
            }
            if kit::quiet_button(ui, "Back to setup")
                .on_hover_text("Returns to rehearsal setup.")
                .clicked()
            {
                send(out, Phase2Msg::Close);
            }
        });
    });
}
