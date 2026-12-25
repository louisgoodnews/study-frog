use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Pushes a phase two message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draws a game header with its title and a close button on the right.
pub(in super::super) fn header_with_close(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(text(ui, title, Tier::Heading).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if kit::quiet_button(ui, &ui_text("games-close"))
                .on_hover_text(ui_text("games-back-to-setup-hint"))
                .clicked()
            {
                send(out, Phase2Msg::Close);
            }
        });
    });
    ui.add_space(6.0);
}

/// Draws the actions at the end of a game: the missed items to review and the way on.
pub(in super::super) fn debrief_actions(missed: &[Uid], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if !missed.is_empty() {
            let count = missed.len().to_string();
            if kit::primary_button(
                ui,
                &ui_text_args("games-drill-missed", &[("count", &count)]),
            )
            .on_hover_text(ui_text("games-drill-missed-flip-hint"))
            .clicked()
            {
                send(out, Phase2Msg::DrillMissed(missed.to_vec()));
            }
        }
        if kit::quiet_button(ui, &ui_text("games-back-to-setup"))
            .on_hover_text(ui_text("games-back-to-setup-hint"))
            .clicked()
        {
            send(out, Phase2Msg::Close);
        }
    });
}

/// Draw the 3-heart Survival run and debrief.
pub(in super::super) fn draw_survival(s: &SurvivalSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header_with_close(&ui_text("games-survival-title"), ui, out);
    let hearts = s.hearts.to_string();
    let streak = s.streak.to_string();
    let best = s.best_streak.to_string();
    ui.label(
        RichText::new(ui_text_args(
            "games-survival-hud",
            &[("hearts", &hearts), ("streak", &streak), ("best", &best)],
        ))
        .color(p.text_weak),
    );
    ui.add_space(6.0);

    let Some(item) = current_survival_item(s) else {
        let d = survival_debrief(s);
        let headline = ui_text(match s.outcome {
            SurvivalOutcome::Cleared => "games-survival-cleared",
            _ => "games-survival-out",
        });
        let pct = d.accuracy_pct.to_string();
        let answered = d.answered.to_string();
        let best = d.best_streak.to_string();
        let due = d.due_or_weak_count.to_string();
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, headline, Tier::Heading).strong());
            ui.label(ui_text_args(
                "games-survival-debrief",
                &[
                    ("pct", &pct),
                    ("answered", &answered),
                    ("best", &best),
                    ("due", &due),
                ],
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
                if kit::primary_button(ui, &ui_text("games-correct"))
                    .on_hover_text(ui_text("games-survival-correct-hint"))
                    .clicked()
                {
                    send(out, Phase2Msg::SurvivalRate(true));
                }
                if kit::quiet_button(ui, &ui_text("games-survival-missed"))
                    .on_hover_text(ui_text("games-survival-missed-hint"))
                    .clicked()
                {
                    send(out, Phase2Msg::SurvivalRate(false));
                }
            });
        } else if kit::primary_button(ui, &ui_text("games-show-answer"))
            .on_hover_text(ui_text("games-survival-reveal-hint"))
            .clicked()
        {
            send(out, Phase2Msg::SurvivalReveal);
        }
    });
}
