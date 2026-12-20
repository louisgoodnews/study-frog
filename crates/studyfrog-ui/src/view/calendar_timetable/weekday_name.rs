use super::*;

/// Returns the English name of a weekday index, where zero is Monday and any value above six is Sunday.
pub(in super::super) fn weekday_name(idx: u8) -> &'static str {
    match idx {
        0 => "Monday",
        1 => "Tuesday",
        2 => "Wednesday",
        3 => "Thursday",
        4 => "Friday",
        5 => "Saturday",
        _ => "Sunday",
    }
}

/// Returns the title of the stack with the given id, when the vault has it.
pub(in super::super) fn stack_title(state: &State, uid: Option<Uid>) -> Option<String> {
    let uid = uid?;
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// Draw the weekly academic timetable.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;

    if let Some(form) = &p.timetable_form {
        draw_form(state, form, ui, out);
        return;
    }

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Weekly Academic Timetable")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if kit::primary_button(ui, "+ Add lecture / class")
                .on_hover_text("Adds a lecture or class to the timetable.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::OpenTimetableForm(None)));
            }
        });
    });

    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for day in 0..7 {
                let day_entries: Vec<&TimetableEntry> = p
                    .timetable
                    .iter()
                    .filter(|e| e.day_of_week == day)
                    .collect();

                if day >= 5 && day_entries.is_empty() {
                    continue; // Skip empty weekends
                }

                draw_day_group(state, day, &day_entries, ui, out);
            }
        });
}

/// Draws the heading of one weekday and its lecture cards, or a note when the day has none.
pub(in super::super) fn draw_day_group(
    state: &State,
    day: u8,
    entries: &[&TimetableEntry],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    kit::section(ui, weekday_name(day));
    if entries.is_empty() {
        ui.label(RichText::new("No scheduled lectures or lessons").color(pal.text_weak));
        ui.add_space(6.0);
        return;
    }
    for &entry in entries {
        draw_entry_card(state, entry, ui, out);
    }
    ui.add_space(6.0);
}
