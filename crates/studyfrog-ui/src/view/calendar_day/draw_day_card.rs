use super::*;

/// Draws the card of one event in the day view with its kind, title, time span, duration and stack.
pub(in super::super) fn draw_day_card(
    state: &State,
    s: &Session,
    o: &Occurrence,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let end = o.start_minute + o.duration_min;
    let time_span = format!(
        "{}–{}",
        format_minute(o.start_minute),
        format_minute(end % 1440)
    );
    let stack_info =
        stack_title(state, s.stack).map_or(String::new(), |t| format!(" · Stack: {t}"));

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::pill(ui, event_kind_name(s.kind), kind_color(&pal, s.kind));
            ui.label(RichText::new(&s.title).strong());
            ui.label(
                RichText::new(format!(
                    "{time_span} ({duration}m)",
                    duration = o.duration_min
                ))
                .weak(),
            );
        });
        if !stack_info.is_empty() || !s.notes.is_empty() {
            ui.label(format!("{}{}", s.notes, stack_info));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if s.kind == EventKind::Study
                && ui
                    .button(format!("Start rehearsal for {}", s.title))
                    .on_hover_text("Starts a rehearsal of this stack now.")
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Rehearse(s.id)));
            }
            if ui
                .small_button("Edit")
                .on_hover_text("Opens this for editing.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Edit(s.id)));
            }
            if s.repeat != Repeat::Never
                && ui
                    .small_button("Skip today")
                    .on_hover_text("Skips this item for today.")
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Skip(s.id, o.date)));
            }
            if ui
                .small_button("Delete")
                .on_hover_text("Deletes this study session.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Delete(s.id)));
            }
        });
    });
}
