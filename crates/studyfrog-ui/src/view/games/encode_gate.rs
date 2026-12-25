//! Initial Learning (`Encode`) -> `RetrievalGate` view (`EPIC-080`).
mod rest;
use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::encode_gate::{
    EncodeGateSession, EncodePhase, ScaffoldKind, current_encode_item,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::games::{ui_text, ui_text_args};
use crate::view::kit;

/// Pushes a phase two message onto the output.
fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Returns the label of a scaffold kind.
fn scaffold_label(kind: ScaffoldKind) -> String {
    ui_text(match kind {
        ScaffoldKind::WorkedCue => "games-encode-worked-cue",
        ScaffoldKind::ElaborativePrompt => "games-encode-self-explain",
        ScaffoldKind::ConceptChunk => "games-encode-concept-chunk",
    })
}

/// Draw the Initial Learning (`Encode`) flow and debrief.
pub(super) fn draw(s: &EncodeGateSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.label(text(ui, ui_text("games-encode-title"), Tier::Heading).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if kit::quiet_button(ui, &ui_text("games-encode-skip"))
                .on_hover_text(ui_text("games-encode-skip-hint"))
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

    let cur = (s.index + 1).to_string();
    let tot = s.items.len().to_string();
    let scaffold = scaffold_label(item.scaffold);
    ui.label(
        RichText::new(ui_text_args(
            "games-encode-progress",
            &[("current", &cur), ("total", &tot), ("scaffold", &scaffold)],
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
                } else if kit::quiet_button(ui, &ui_text("games-encode-preview"))
                    .on_hover_text(ui_text("games-encode-preview-hint"))
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeReveal);
                }
                ui.add_space(8.0);
                if kit::primary_button(ui, &ui_text("games-encode-test-gate"))
                    .on_hover_text(ui_text("games-encode-test-gate-hint"))
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeProceed);
                }
            }
            EncodePhase::RetrievalGate => {
                ui.label(RichText::new(ui_text("games-encode-gate-prompt")).color(p.text_weak));
                ui.add_space(6.0);
                if s.revealed {
                    ui.separator();
                    ui.label(&item.answer);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if kit::primary_button(ui, &ui_text("games-encode-recalled"))
                            .on_hover_text(ui_text("games-encode-recalled-hint"))
                            .clicked()
                        {
                            send(out, Phase2Msg::EncodeSubmit(true));
                        }
                        if kit::quiet_button(ui, &ui_text("games-missed"))
                            .on_hover_text(ui_text("games-encode-missed-hint"))
                            .clicked()
                        {
                            send(out, Phase2Msg::EncodeSubmit(false));
                        }
                    });
                } else if kit::primary_button(ui, &ui_text("games-encode-reveal"))
                    .on_hover_text(ui_text("games-encode-reveal-hint"))
                    .clicked()
                {
                    send(out, Phase2Msg::EncodeReveal);
                }
            }
            EncodePhase::Passed | EncodePhase::Skipped => {}
        }
    });
}
