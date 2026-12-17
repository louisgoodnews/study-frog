//! The calendar's side panel (EPIC-073, STORY-0228): the chosen day's sessions, the planned reviews, what is coming up
//! and the entry button. The entries are cards in the redesign style; the actions are the same as before.
mod rest;
use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::{EventKind, Occurrence, Repeat, Session, event_kind_name};
use studyfrog_core::civil::{add_days, format_date, format_minute};
use studyfrog_core::uid::Uid;

use crate::msg::Msg;
use crate::planner::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::{home_hero, kit};

/// How many days ahead the calendar sidebar lists upcoming occurrences.
const UPCOMING_DAYS: i64 = 14;

/// Pushes a planner message onto the output.
fn plan(out: &mut Vec<Msg>, m: PlanMsg) {
    out.push(Msg::Plan(m));
}

/// Returns the title of the stack with the given id, when the vault has it.
fn stack_title(state: &State, uid: Option<Uid>) -> Option<String> {
    let uid = uid?;
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// The sessions of the chosen day, the add button, the planned reviews and the list of what is coming up.
pub(super) fn side(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
    super::exam_scheduler::side_section(state, ui, out);
    ui.add_space(14.0);
    kit::section(ui, "Planned reviews");
    super::calendar_reviews::side_section(state, scope, ui, out);
    ui.add_space(14.0);
    kit::section(ui, "Coming up");
    upcoming(state, scope, ui);
}
