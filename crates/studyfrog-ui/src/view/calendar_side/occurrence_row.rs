use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws one planned occurrence as a row with its time and its stack.
pub(in super::super) fn occurrence_row(
    state: &State,
    (s, o): (&Session, &Occurrence),
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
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
                    .button(label_args(
                        lang,
                        "calendar-day-rehearse",
                        &[("title", &s.title)],
                    ))
                    .on_hover_text(label(lang, "calendar-day-rehearse-hint"))
                    .clicked()
            {
                plan(out, PlanMsg::Rehearse(s.id));
            }
            let memory = s.stack.filter(|_| s.kind == EventKind::Study);
            super::super::memory::entry::offer(ui, memory, &s.title, out);
            if ui
                .small_button(label_args(
                    lang,
                    "calendar-side-edit",
                    &[("title", &s.title)],
                ))
                .on_hover_text(label(lang, "calendar-day-edit-hint"))
                .clicked()
            {
                plan(out, PlanMsg::Edit(s.id));
            }
            if s.repeat != Repeat::Never
                && ui
                    .small_button(label_args(
                        lang,
                        "calendar-side-skip",
                        &[("title", &s.title)],
                    ))
                    .on_hover_text(label(lang, "calendar-side-skip-hint"))
                    .clicked()
            {
                plan(out, PlanMsg::Skip(s.id, o.date));
            }
            if ui
                .small_button(label_args(
                    lang,
                    "calendar-side-delete",
                    &[("title", &s.title)],
                ))
                .on_hover_text(label(lang, "calendar-side-delete-hint"))
                .clicked()
            {
                plan(out, PlanMsg::Delete(s.id));
            }
        });
    });
    ui.add_space(6.0);
}
