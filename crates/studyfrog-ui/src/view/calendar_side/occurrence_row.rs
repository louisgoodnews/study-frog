use super::*;

/// Draws one planned occurrence as a row with its time and its stack.
pub(in super::super) fn occurrence_row(
    state: &State,
    (s, o): (&Session, &Occurrence),
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let end = o.start_minute + o.duration_min;
    let when = format!(
        "{}–{}",
        format_minute(o.start_minute),
        format_minute(end % 1440)
    );
    let stack = stack_title(state, s.stack).map_or(String::new(), |t| format!(" · {t}"));
    let pal = palette_of(ui);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::pill(ui, event_kind_name(s.kind), kind_color(&pal, s.kind));
            ui.label(RichText::new(&s.title).strong());
        });
        ui.label(format!("{when}{stack}"));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if s.kind == EventKind::Study
                && ui
                    .button(format!("Start rehearsal for {}", s.title))
                    .on_hover_text("Starts a rehearsal of this stack now.")
                    .clicked()
            {
                plan(out, PlanMsg::Rehearse(s.id));
            }
            let memory = s.stack.filter(|_| s.kind == EventKind::Study);
            super::super::memory::entry::offer(ui, memory, &s.title, out);
            if ui
                .small_button(format!("Edit {}", s.title))
                .on_hover_text("Opens this for editing.")
                .clicked()
            {
                plan(out, PlanMsg::Edit(s.id));
            }
            if s.repeat != Repeat::Never
                && ui
                    .small_button(format!("Skip {} today", s.title))
                    .on_hover_text("Skips this occurrence of the session.")
                    .clicked()
            {
                plan(out, PlanMsg::Skip(s.id, o.date));
            }
            if ui
                .small_button(format!("Delete {}", s.title))
                .on_hover_text("Deletes this after you confirm.")
                .clicked()
            {
                plan(out, PlanMsg::Delete(s.id));
            }
        });
    });
    ui.add_space(6.0);
}
