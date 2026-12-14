//! Calendar messages that only change the planner's state, or ask for effects of the planner itself. They work on the
//! state in place; `planner.rs` sends the messages that call other modules elsewhere.
use crate::effect::{Effect, EffectPlanner, EffectVault};
use crate::plan_msg::PlanMsg;
use crate::planner::Planner;
use crate::planner_ops::{
    changed, failed, loaded, month_of, save, save_timetable, shift_month, shift_period, show_month,
    with, with_sessions,
};
use crate::session_form::{apply_form_edit, form_from, form_new};
use crate::state::State;
use crate::timetable_form::{timetable_form_from, timetable_form_new};

/// Applies one calendar message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: PlanMsg) -> Vec<Effect> {
    let p = (*state.planner).clone();
    match msg {
        PlanMsg::Loaded(Ok((sessions, today))) => with(state, loaded(p, sessions, today)),
        PlanMsg::Loaded(Err(e)) => failed(state, e),
        PlanMsg::SetViewMode(view_mode) => with(state, Planner { view_mode, ..p }),
        PlanMsg::ShiftPeriod(delta) => with(state, shift_period(p, delta)),
        PlanMsg::TimetableLoaded(Ok(timetable)) => with(state, Planner { timetable, ..p }),
        PlanMsg::TimetableLoaded(Err(e)) => failed(state, e),
        PlanMsg::HomeworkLoaded(Ok((homework, now))) => with(
            state,
            Planner {
                homework,
                homework_now: Some(now),
                ..p
            },
        ),
        PlanMsg::HomeworkLoaded(Err(e)) => failed(state, e),
        PlanMsg::PeekDue => vec![Effect::Vault(EffectVault::PeekReminders)],
        PlanMsg::DuePeeked(Ok(due)) => with(
            state,
            Planner {
                due_peek: Some(due),
                ..p
            },
        ),
        PlanMsg::DuePeeked(Err(e)) => failed(state, e),
        PlanMsg::OpenTimetableForm(entry) => {
            let form = entry
                .as_ref()
                .map(timetable_form_from)
                .unwrap_or_else(|| timetable_form_new(0));
            with(
                state,
                Planner {
                    timetable_form: Some(form),
                    timetable_error: None,
                    ..p
                },
            )
        }
        PlanMsg::CloseTimetableForm => with(
            state,
            Planner {
                timetable_form: None,
                timetable_error: None,
                ..p
            },
        ),
        PlanMsg::SaveTimetable(_) => save_timetable(state),
        PlanMsg::DeleteTimetable(id) => {
            vec![Effect::Planner(EffectPlanner::DeleteTimetable(id))]
        }
        PlanMsg::TimetableChanged(Ok(timetable)) => {
            with(
                state,
                Planner {
                    timetable,
                    timetable_form: None,
                    timetable_error: None,
                    ..p
                },
            );
            vec![Effect::Planner(EffectPlanner::LoadSessions)]
        }
        PlanMsg::TimetableChanged(Err(e)) => failed(state, e),
        PlanMsg::Month(delta) => with(state, shift_month(p, delta)),
        PlanMsg::ShowMonth(day) => with(state, show_month(p, day)),
        PlanMsg::Today => {
            let sessions = p.sessions.clone();
            let p = Planner {
                month: month_of(p.today),
                selected: p.today,
                ..p
            };
            with(state, with_sessions(p, sessions))
        }
        PlanMsg::Select(selected) => with(state, Planner { selected, ..p }),
        PlanMsg::New => with(
            state,
            Planner {
                form: Some(form_new(p.selected)),
                form_error: None,
                ..p
            },
        ),
        PlanMsg::Edit(id) => {
            let form = p.sessions.iter().find(|s| s.id == id).map(form_from);
            with(state, Planner { form, ..p })
        }
        PlanMsg::CloseForm => with(
            state,
            Planner {
                form: None,
                form_error: None,
                ..p
            },
        ),
        PlanMsg::Form(edit) => {
            let form = p.form.clone().map(|f| apply_form_edit(f, edit));
            with(state, Planner { form, ..p })
        }
        PlanMsg::Save => save(state),
        PlanMsg::Delete(id) => vec![Effect::Planner(EffectPlanner::DeleteSession(id))],
        PlanMsg::Skip(id, date) => {
            vec![Effect::Planner(EffectPlanner::CancelOccurrence(id, date))]
        }
        PlanMsg::Changed(result) => changed(state, result),
        PlanMsg::SetStackDueDate {
            stack,
            date,
            reminders,
        } => crate::deadline_ui::set_due_date(state, stack, date, reminders),
        PlanMsg::StackDeadline(stack) => crate::deadline_ui::open_in_place(state, stack),
        PlanMsg::Rehearse(id) => crate::planner_rehearse::rehearse_in_place(state, id),
        _ => unreachable!("planner.rs sends the messages that call other modules elsewhere"),
    }
}
