//! The end-of-run screen: draws the header, the counts, the review list and the extra cards.

use super::*;
use crate::view::reports::i18n::text;

/// The result's gradient header: the outcome and the way back.
const SUMMARY_HEADER_HEIGHT: f32 = 72.0;

/// Heading and the way back on top, the counts, then one card per item in a scrolling list.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    shortcuts(run, ui, out);
    let outer_h = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("summary-outer-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let stopped = run.session.run.state == RunState::Aborted;
            let title = text(
                lang,
                if stopped {
                    "summary-run-stopped"
                } else {
                    "summary-run-finished"
                },
            );
            gradient_panel::panel(ui, SUMMARY_HEADER_HEIGHT, |ui, s| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(title.as_ref())
                            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                            .strong()
                            .color(s.gradient_text),
                    );
                    ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                        let button = egui::Button::new(
                            RichText::new(text(lang, "summary-back-to-setup"))
                                .color(s.gradient_text),
                        )
                        .fill(s.gradient[0])
                        .min_size(egui::vec2(0.0, crate::theme::MIN_TARGET));
                        if ui
                            .add(button)
                            .on_hover_text(text(lang, "summary-back-to-setup-hint"))
                            .clicked()
                        {
                            out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
                        }
                    });
                });
            });
            counts(run, lang, ui);
            format_line::line(state, run, ui);
            ui.weak(crate::run_time::run_line(
                run.session.run.plan.pacing,
                studyfrog_rehearsal::pacing::run_active_ms(&run.events),
                summarize(&run.events, &run.latencies)
                    .rated
                    .iter()
                    .sum::<usize>() as u32,
            ));
            let updates = run.session.run.plan.effect == ScheduleEffect::UpdateSchedule;
            if !updates {
                ui.weak(text(lang, "summary-practice-only"));
            }
            let rows = review_rows(run);
            if !rows.is_empty() {
                ui.add_space(4.0);
                kit::section(ui, &text(lang, "summary-review-heading"));
                let diary_active = run
                    .diary_prompt
                    .as_ref()
                    .is_some_and(|p| !p.skipped && !p.saved);
                let reserve_bottom = if diary_active { 190.0 } else { 36.0 };
                let review_height = (outer_h - 240.0 - reserve_bottom).max(240.0);
                egui::ScrollArea::vertical()
                    .id_salt("summary-review-scroll")
                    .auto_shrink([false, true])
                    .max_height(review_height)
                    .show(ui, |ui| {
                        for row in &rows {
                            summary_items::card(run, row, updates, &state.lang, ui, out);
                        }
                    });
            }
            ui.add_space(4.0);
            crate::view::games::draw_unlock_reveal(state, ui, out);
            crate::view::run_diary_prompt::draw(state, run, ui, out);
            crate::view::games::draw_bio_checkin(state, false, ui, out);
        });
}
