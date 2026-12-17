use super::*;

/// Draw the Sequence ordering game and debrief.
pub(in super::super) fn draw_sequence(s: &SequenceSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
