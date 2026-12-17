use super::*;

/// Draws the heading of one weekday and its lecture cards, or a note when the day has none.
pub(in crate::view::calendar_timetable) fn draw_day_group(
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

/// Draws the card of one timetable entry with its class pill, time span and stack.
pub(in crate::view::calendar_timetable) fn draw_entry_card(
    state: &State,
    entry: &TimetableEntry,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let end_min = entry.start_minute + entry.duration_min;
    let time_span = format!(
        "{}–{}",
        format_minute(entry.start_minute),
        format_minute(end_min % 1440)
    );
    let stack_name = stack_title(state, entry.stack_uid);

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::pill(ui, "Class", pal.accent);
            ui.label(RichText::new(&entry.title).strong());
            ui.label(RichText::new(format!("{time_span} ({} min)", entry.duration_min)).weak());
        });

        let mut meta = Vec::new();
        if let Some(loc) = &entry.location {
            meta.push(format!("Room: {loc}"));
        }
        if let Some(inst) = &entry.instructor {
            meta.push(format!("Instructor: {inst}"));
        }
        if let Some(st) = &stack_name {
            meta.push(format!("Stack: {st}"));
        }
        if !meta.is_empty() {
            ui.label(RichText::new(meta.join("  ·  ")).color(pal.text_weak));
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(stack_id) = entry.stack_uid {
                let clicked = ui
                    .button("Rehearse stack")
                    .on_hover_text("Starts a rehearsal of this stack.")
                    .clicked();
                if clicked {
                    out.push(Msg::Plan(PlanMsg::Rehearse(stack_id)));
                }
            }
            if ui
                .small_button("Edit")
                .on_hover_text("Opens this for editing.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::OpenTimetableForm(Some(entry.clone()))));
            }
            if ui
                .small_button("Delete")
                .on_hover_text("Deletes this timetable entry after you confirm.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::DeleteTimetable(entry.id)));
            }
        });
    });
    ui.add_space(4.0);
}

/// The weekly timetable, one heading per weekday that has lessons.
pub(crate) fn timetable_panel(state: &State, ui: &mut egui::Ui) {
    ui.label(RichText::new("Timetable").strong());
    let entries = &state.planner.timetable;
    if entries.is_empty() {
        ui.label("No lectures or lessons yet. Add them in the Calendar's Timetable view.");
        return;
    }
    for (day, name) in DAY_NAMES.iter().enumerate() {
        let lessons = lessons_on_weekday(entries, day as u8);
        if lessons.is_empty() {
            continue;
        }
        ui.add_space(4.0);
        ui.label(RichText::new(*name).strong());
        for lesson in lessons {
            ui.label(lesson_label(lesson));
        }
    }
}
