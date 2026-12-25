use super::*;
use crate::model::ui_language::{label, label_args};

/// The first hour shown in the day view.
pub(in super::super) const START_HOUR: u16 = 6;

/// The hour at which the day view ends.
pub(in super::super) const END_HOUR: u16 = 22;

/// Returns the title of the stack with the given id, when the vault has that stack.
pub(in super::super) fn stack_title(state: &State, uid: Option<Uid>) -> Option<String> {
    let uid = uid?;
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// Draw the single-day schedule agenda.
pub fn draw(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    let _pal = palette_of(ui);

    ui.horizontal(|ui| {
        let agenda = label_args(
            &state.lang,
            "calendar-day-agenda-for",
            &[("date", &format_date(p.selected))],
        );
        ui.label(
            RichText::new(agenda)
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if kit::primary_button(ui, &label(&state.lang, "calendar-day-add-session"))
                .on_hover_text(label(&state.lang, "calendar-day-add-session-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::New));
            }
        });
    });

    ui.add_space(8.0);

    // Reviews summary banner for this day
    let day_num = studyfrog_core::civil::date_to_days(p.selected);
    let day_reviews: Vec<_> = p.reviews.iter().filter(|r| r.day == day_num).collect();
    if !day_reviews.is_empty() {
        home_hero::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label(&state.lang, "calendar-day-due-reviews")).strong());
                let total_due: usize = day_reviews.iter().map(|r| r.items.len()).sum();
                ui.label(label_args(
                    &state.lang,
                    "calendar-day-due-summary",
                    &[
                        ("items", &total_due.to_string()),
                        ("stacks", &day_reviews.len().to_string()),
                    ],
                ));
            });
        });
        ui.add_space(6.0);
    }

    if let Some(now) = p.homework_now {
        let due = homework_marks::due_for(p, p.selected, scope);
        homework_marks::day_card(ui, &due, now, &palette_of(ui));
    }

    // Hourly agenda timeline
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let day_events: Vec<&Occurrence> = p
                .shown
                .iter()
                .filter(|o| o.date == p.selected)
                .filter(|o| {
                    scope.is_none_or(|u| {
                        p.sessions
                            .iter()
                            .any(|s| s.id == o.session && s.stack == Some(u))
                    })
                })
                .collect();

            for hour in START_HOUR..=END_HOUR {
                draw_day_hour_slot(state, hour, &day_events, ui, out);
            }
        });
}

/// Draws one hour of the day view with its time label and the events that start in that hour.
pub(in super::super) fn draw_day_hour_slot(
    state: &State,
    hour: u16,
    events: &[&Occurrence],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let row_min = hour * 60;
    let row_max = row_min + 60;

    let slot_events: Vec<&&Occurrence> = events
        .iter()
        .filter(|o| o.start_minute >= row_min && o.start_minute < row_max)
        .collect();

    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2(60.0, 36.0), |ui| {
            ui.label(
                RichText::new(format!("{hour:02}:00"))
                    .monospace()
                    .color(pal.text_weak),
            );
        });

        ui.vertical(|ui| {
            if slot_events.is_empty() {
                ui.add_space(18.0);
                ui.separator();
            } else {
                for &occ in slot_events {
                    if let Some(session) =
                        state.planner.sessions.iter().find(|s| s.id == occ.session)
                    {
                        draw_day_card(state, session, occ, ui, out);
                    }
                }
            }
        });
    });
    ui.add_space(4.0);
}
