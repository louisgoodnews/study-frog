use super::*;

/// How many days ahead the calendar sidebar lists upcoming occurrences.
pub(in super::super) const UPCOMING_DAYS: i64 = 14;

/// Pushes a planner message onto the output.
pub(in super::super) fn plan(out: &mut Vec<Msg>, m: PlanMsg) {
    out.push(Msg::Plan(m));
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

/// The sessions of the chosen day, the add button, the planned reviews and the list of what is coming up.
pub(in super::super) fn side(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    ui.label(
        RichText::new(format!("Sessions on {}", format_date(p.selected)))
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .strong(),
    );
    ui.add_space(4.0);
    let day: Vec<&Occurrence> = p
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
    if day.is_empty() {
        ui.weak("Nothing planned for this day.");
    }
    for o in day {
        if let Some(s) = p.sessions.iter().find(|s| s.id == o.session) {
            occurrence_row(state, (s, o), ui, out);
        }
    }
    ui.add_space(8.0);
    if kit::primary_button(ui, "Add to calendar")
        .on_hover_text("Adds this to the calendar.")
        .clicked()
    {
        plan(out, PlanMsg::New);
    }
    ui.add_space(14.0);
    kit::section(ui, "Exam Scheduler");
    super::super::exam_scheduler::side_section(state, ui, out);
    ui.add_space(14.0);
    kit::section(ui, "Planned reviews");
    super::super::calendar_reviews::side_section(state, scope, ui, out);
    ui.add_space(14.0);
    kit::section(ui, "Coming up");
    upcoming(state, scope, ui);
}

/// Draws the list of upcoming occurrences within the next days, for the given scope.
pub(in super::super) fn upcoming(state: &State, scope: Option<Uid>, ui: &mut egui::Ui) {
    let p = &state.planner;
    let pal = palette_of(ui);
    let all = occurrences_all(&p.sessions, p.today, add_days(p.today, UPCOMING_DAYS));
    let list: Vec<_> = all
        .into_iter()
        .filter(|o| {
            scope.is_none_or(|u| {
                p.sessions
                    .iter()
                    .any(|s| s.id == o.session && s.stack == Some(u))
            })
        })
        .collect();
    if list.is_empty() {
        ui.weak("Nothing in the next two weeks.");
    }
    for o in list.iter().take(12) {
        let Some(s) = p.sessions.iter().find(|s| s.id == o.session) else {
            continue;
        };
        ui.horizontal(|ui| {
            kit::pill(ui, event_kind_name(s.kind), kind_color(&pal, s.kind));
            ui.label(format!(
                "{} {}  {}",
                format_date(o.date),
                format_minute(o.start_minute),
                s.title
            ));
        });
    }
}
