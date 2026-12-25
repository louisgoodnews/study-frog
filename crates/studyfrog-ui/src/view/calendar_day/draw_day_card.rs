use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws the card of one event in the day view with its kind, title, time span, duration and stack.
pub(in super::super) fn draw_day_card(
    state: &State,
    s: &Session,
    o: &Occurrence,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let pal = palette_of(ui);
    let end = o.start_minute + o.duration_min;
    let time_span = format!(
        "{}–{}",
        format_minute(o.start_minute),
        format_minute(end % 1440)
    );
    let stack_info = stack_title(state, s.stack).map_or(String::new(), |t| {
        format!(
            " · {}",
            label_args(lang, "calendar-day-stack-info", &[("stack", &t)])
        )
    });

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::pill(ui, event_kind_name(s.kind), kind_color(&pal, s.kind));
            ui.label(RichText::new(&s.title).strong());
            ui.label(
                RichText::new(label_args(
                    lang,
                    "calendar-day-time-span",
                    &[
                        ("span", &time_span),
                        ("duration", &o.duration_min.to_string()),
                    ],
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
                    .button(label_args(
                        lang,
                        "calendar-day-rehearse",
                        &[("title", &s.title)],
                    ))
                    .on_hover_text(label(lang, "calendar-day-rehearse-hint"))
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Rehearse(s.id)));
            }
            if ui
                .small_button(label(lang, "calendar-day-edit"))
                .on_hover_text(label(lang, "calendar-day-edit-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Edit(s.id)));
            }
            if s.repeat != Repeat::Never
                && ui
                    .small_button(label(lang, "calendar-day-skip"))
                    .on_hover_text(label(lang, "calendar-day-skip-hint"))
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Skip(s.id, o.date)));
            }
            if ui
                .small_button(label(lang, "calendar-day-delete"))
                .on_hover_text(label(lang, "calendar-day-delete-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Delete(s.id)));
            }
        });
    });
}
