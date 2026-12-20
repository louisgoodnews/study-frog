use super::*;

/// Pushes a phase two message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draws a game header with its title and a close button on the right.
pub(in super::super) fn header_with_close(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(text(ui, title, Tier::Heading).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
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

/// Draws the actions at the end of a game: the missed items to review and the way on.
pub(in super::super) fn debrief_actions(missed: &[Uid], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
pub(in super::super) fn draw_survival(s: &SurvivalSession, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
