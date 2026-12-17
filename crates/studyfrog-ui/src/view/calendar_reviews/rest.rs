use super::*;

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
pub(in crate::view::calendar_reviews) fn entry_card(
    state: &State,
    e: &PlanEntry,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let title = title_of(state, e.stack);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(line(state, e));
        ui.horizontal_wrapped(|ui| {
            if let Some(stack_uid) = e.stack
                && ui
                    .button(format!("Rehearse {title}"))
                    .on_hover_text("Starts a rehearsal of this item.")
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Rehearse(stack_uid)));
            }
            super::super::memory::entry::offer(ui, e.stack, &title, out);
            if ui
                .button(format!("Open {title}"))
                .on_hover_text("Opens the item this review is for.")
                .clicked()
            {
                send(out, ReviewMsg::OpenStack(e.stack));
            }
            if ui
                .button(format!("Move {title} reviews…"))
                .on_hover_text("Moves the reviews of this item to another day.")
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
        if let Some(text) = date_picker::date_field(ui, "Move reviews to", &form.text, today) {
            send(out, ReviewMsg::MoveText(text));
        }
        ui.horizontal(|ui| {
            if ui
                .button("Move")
                .on_hover_text("Moves this to another place.")
                .clicked()
            {
                send(out, ReviewMsg::Confirm);
            }
            if ui
                .button("Cancel move")
                .on_hover_text("Cancels the move.")
                .clicked()
            {
                send(out, ReviewMsg::Cancel);
            }
        });
    });
}

/// The section under the chosen day: the planned reviews of that day, the setting and the undo.
pub(crate) fn side_section(
    state: &State,
    scope: Option<Uid>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let mut on = crate::planner_reviews::shown(state);
    if ui
        .checkbox(&mut on, "Show the reviews the schedule plans")
        .changed()
    {
        send(out, ReviewMsg::Show(on));
    }
    if state.planner.undo.is_some()
        && ui
            .button("Undo last move")
            .on_hover_text("Moves the reviews back to where they were.")
            .clicked()
    {
        send(out, ReviewMsg::Undo);
    }
    if !on {
        return;
    }
    let entries = on_day(state, state.planner.selected, scope);
    if entries.is_empty() {
        ui.weak("No reviews planned for this day.");
    }
    for e in entries {
        entry_card(state, e, ui, out);
    }
}
