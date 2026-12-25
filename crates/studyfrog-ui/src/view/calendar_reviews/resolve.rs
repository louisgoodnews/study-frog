use super::*;
use crate::model::ui_language::{label, label_args};

/// Turn the chips let go of into moves, by the day cell under the pointer.
pub fn resolve(dropped: &[Dropped], cells: &[(Date, Rect)], out: &mut Vec<Msg>) {
    for d in dropped {
        if let Some((day, _)) = cells.iter().find(|(_, rect)| rect.contains(d.at)) {
            let to = date_to_days(*day);
            send(
                out,
                ReviewMsg::Drop {
                    stack: d.stack,
                    from: d.from,
                    to,
                },
            );
        }
    }
}

/// Draws the card for a planned review with buttons to rehearse it, open it or move its reviews to another day.
pub(in super::super) fn entry_card(
    state: &State,
    e: &PlanEntry,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let title = title_of(state, e.stack);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(line(state, e));
        ui.horizontal_wrapped(|ui| {
            if let Some(stack_uid) = e.stack
                && ui
                    .button(label_args(
                        lang,
                        "calendar-reviews-rehearse",
                        &[("title", &title)],
                    ))
                    .on_hover_text(label(lang, "calendar-reviews-rehearse-hint"))
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Rehearse(stack_uid)));
            }
            super::super::memory::entry::offer(ui, e.stack, &title, out);
            if ui
                .button(label_args(
                    lang,
                    "calendar-reviews-open",
                    &[("title", &title)],
                ))
                .on_hover_text(label(lang, "calendar-reviews-open-hint"))
                .clicked()
            {
                send(out, ReviewMsg::OpenStack(e.stack));
            }
            if ui
                .button(label_args(
                    lang,
                    "calendar-reviews-move-item",
                    &[("title", &title)],
                ))
                .on_hover_text(label(lang, "calendar-reviews-move-item-hint"))
                .clicked()
            {
                send(out, ReviewMsg::OpenMove(e.stack, e.day));
            }
        });
        let Some(form) = state
            .planner
            .moving
            .as_ref()
            .filter(|f| f.stack == e.stack && f.day == e.day)
        else {
            return;
        };
        let today = date_picker::today_of(state);
        if let Some(text) = date_picker::date_field(
            ui,
            &label(lang, "calendar-reviews-move-to"),
            &form.text,
            today,
        ) {
            send(out, ReviewMsg::MoveText(text));
        }
        ui.horizontal(|ui| {
            if ui
                .button(label(lang, "calendar-reviews-move"))
                .on_hover_text(label(lang, "calendar-reviews-move-hint"))
                .clicked()
            {
                send(out, ReviewMsg::Confirm);
            }
            if ui
                .button(label(lang, "calendar-reviews-cancel-move"))
                .on_hover_text(label(lang, "calendar-reviews-cancel-move-hint"))
                .clicked()
            {
                send(out, ReviewMsg::Cancel);
            }
        });
    });
}

/// The section under the chosen day: the planned reviews of that day, the setting and the undo.
pub fn side_section(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let mut on = crate::planner_reviews::shown(state);
    if ui
        .checkbox(&mut on, label(lang, "calendar-reviews-show"))
        .changed()
    {
        send(out, ReviewMsg::Show(on));
    }
    if state.planner.undo.is_some()
        && ui
            .button(label(lang, "calendar-reviews-undo"))
            .on_hover_text(label(lang, "calendar-reviews-undo-hint"))
            .clicked()
    {
        send(out, ReviewMsg::Undo);
    }
    if !on {
        return;
    }
    let entries = on_day(state, state.planner.selected, scope);
    if entries.is_empty() {
        ui.weak(label(lang, "calendar-reviews-none"));
    }
    for e in entries {
        entry_card(state, e, ui, out);
    }
}
