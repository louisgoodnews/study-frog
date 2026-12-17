use super::*;

/// Draws the debrief of an encode gate session: the items and how each was answered.
pub(in crate::view::games::encode_gate) fn draw_debrief(
    s: &EncodeGateSession,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
