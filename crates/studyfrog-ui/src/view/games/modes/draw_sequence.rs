use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draw the Sequence ordering game and debrief.
pub(in super::super) fn draw_sequence(s: &SequenceSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close(&ui_text("games-sequence-title"), ui, out);
    let moves = s.moves.to_string();
    ui.label(
        RichText::new(ui_text_args("games-sequence-moves", &[("moves", &moves)]))
            .color(p.text_weak),
    );
    ui.add_space(6.0);

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let len = s.current.len();
        let up_lbl = ui_text("games-sequence-up");
        let up_tip = ui_text("games-sequence-up-hint");
        let down_lbl = ui_text("games-sequence-down");
        let down_tip = ui_text("games-sequence-down-hint");
        for (i, step) in s.current.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("{}. {}", i + 1, step.label));
                if !s.submitted {
                    if i > 0
                        && kit::quiet_button(ui, &up_lbl)
                            .on_hover_text(&up_tip)
                            .clicked()
                    {
                        send(out, Phase2Msg::SequenceSwap(i, i - 1));
                    }
                    if i + 1 < len
                        && kit::quiet_button(ui, &down_lbl)
                            .on_hover_text(&down_tip)
                            .clicked()
                    {
                        send(out, Phase2Msg::SequenceSwap(i, i + 1));
                    }
                } else {
                    let ok = step.target_pos == i;
                    let note = ui_text(if ok {
                        "common-ok"
                    } else {
                        "games-sequence-out-of-order"
                    });
                    ui.label(RichText::new(note).color(if ok { p.success } else { p.warning }));
                }
            });
        }
        if !s.submitted {
            ui.add_space(8.0);
            if kit::primary_button(ui, &ui_text("games-sequence-check"))
                .on_hover_text(ui_text("games-sequence-check-hint"))
                .clicked()
            {
                send(out, Phase2Msg::SequenceSubmit);
            }
        } else {
            let d = sequence_debrief(s);
            let exact = d.exact_matches.to_string();
            let total = d.total.to_string();
            let pct = d.accuracy_pct.to_string();
            ui.add_space(6.0);
            ui.label(ui_text_args(
                "games-sequence-result",
                &[("exact", &exact), ("total", &total), ("pct", &pct)],
            ));
            debrief_actions(&d.missed_uids, ui, out);
        }
    });
}
