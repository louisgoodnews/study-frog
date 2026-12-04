//! The calendar screen: state and update logic (STORY-0141, STORY-0142).
use crate::calendar_mode::CalendarViewMode;
use crate::effect::Effect;
pub use crate::plan_msg::PlanMsg;
use crate::session_form::SessionForm;
use crate::state::State;
use crate::timetable_form::TimetableForm;
use studyfrog_calendar::homework::HomeworkItem;
use studyfrog_calendar::session::{Occurrence, Session};
use studyfrog_calendar::timetable::TimetableEntry;
use studyfrog_core::civil::{Date, LocalTime, Weekday, month_grid};

#[path = "planner_exam.rs"]
pub mod exam_sched;

#[path = "planner_apply.rs"]
mod apply;

/// The week starts on Monday.
pub const WEEK_START: Weekday = Weekday::Mon;

/// What the calendar needs to know.
#[derive(Debug, Clone, PartialEq)]
pub struct Planner {
    /// Sessions have been loaded at least once.
    pub loaded: bool,
    /// Active view mode (Month, Week, Day, Timetable).
    pub view_mode: CalendarViewMode,
    /// Today's local date as of the last load.
    pub today: Date,
    /// The visible month.
    pub month: (i32, u8),
    /// The day whose sessions the side panel lists.
    pub selected: Date,
    /// Every stored session.
    pub sessions: Vec<Session>,
    /// Occurrences inside the visible grid (six weeks).
    pub shown: Vec<Occurrence>,
    /// Stored weekly timetable entries.
    pub timetable: Vec<TimetableEntry>,
    /// Form for creating or editing a timetable entry.
    pub timetable_form: Option<TimetableForm>,
    /// Error message for the timetable form.
    pub timetable_error: Option<String>,
    /// The session form, when open.
    pub form: Option<SessionForm>,
    /// Why the last save was refused.
    pub form_error: Option<String>,
    /// Homework items, shown as deadline markers.
    pub homework: Vec<HomeworkItem>,
    /// The clock the homework was read at, for urgency; `None` until it is read.
    pub homework_now: Option<LocalTime>,
    /// The reminders due at the last `reminders due`; `None` until one was read.
    pub due_peek: Option<studyfrog_calendar::reminders::DueAll>,
    /// The homework screen's tab, dialog and last error.
    pub homework_ui: crate::homework_msg::HomeworkUi,
    /// The reviews the schedule planned for the visible grid.
    pub reviews: Vec<studyfrog_calendar::review_plan::PlanEntry>,
    /// The entry whose date is being chosen.
    pub moving: Option<crate::planner_reviews::MoveForm>,
    /// How to take back the last move of reviews.
    pub undo: Option<Vec<studyfrog_service::review_plan::Prior>>,
    /// Persisted exam preparation plans (EPIC-076).
    pub exam_plans: Vec<studyfrog_calendar::exam_plan::ExamPlan>,
    /// Open Exam Scheduler form, if any.
    pub exam_form: Option<exam_sched::ExamSchedForm>,
}

impl Default for Planner {
    fn default() -> Self {
        let epoch = Date {
            year: 1970,
            month: 1,
            day: 1,
        };
        Planner {
            loaded: false,
            due_peek: None,
            view_mode: CalendarViewMode::Month,
            today: epoch,
            month: (1970, 1),
            selected: epoch,
            sessions: Vec::new(),
            shown: Vec::new(),
            timetable: Vec::new(),
            timetable_form: None,
            timetable_error: None,
            form: None,
            form_error: None,
            homework: Vec::new(),
            homework_now: None,
            homework_ui: crate::homework_msg::HomeworkUi::default(),
            reviews: Vec::new(),
            moving: None,
            undo: None,
            exam_plans: Vec::new(),
            exam_form: None,
        }
    }
}

/// The six-week grid of the visible month.
pub fn grid_of(month: (i32, u8)) -> [Date; 42] {
    month_grid(month.0, month.1, WEEK_START)
}

/// Handle the calendar messages.
pub fn update(state: State, msg: PlanMsg) -> (State, Vec<Effect>) {
    let refresh = matches!(
        msg,
        PlanMsg::Loaded(Ok(_))
            | PlanMsg::Month(_)
            | PlanMsg::ShowMonth(_)
            | PlanMsg::ShiftPeriod(_)
            | PlanMsg::Today
    );
    let (state, mut effects) = update_one(state, msg);
    if refresh {
        effects.extend(crate::planner_reviews::reload(&state));
        effects.push(Effect::LoadHomework);
    }
    (state, effects)
}

/// Sends each calendar message to its group: the state changes in place, the others call their own modules.
fn update_one(state: State, msg: PlanMsg) -> (State, Vec<Effect>) {
    match msg {
        PlanMsg::StackDeadline(stack) => crate::deadline_ui::open(state, stack),
        PlanMsg::SetStackDueDate {
            stack,
            date,
            reminders,
        } => crate::deadline_ui::set_due_date(state, stack, date, reminders),
        PlanMsg::Rehearse(id) => crate::planner_rehearse::rehearse(state, id),
        PlanMsg::Memory(stack) => crate::planner_rehearse::memory(state, stack),
        PlanMsg::Reviews(m) => crate::planner_reviews::update(state, m),
        PlanMsg::ExamSched(m) => exam_sched::update(state, m),
        m => {
            let mut state = state;
            let fx = apply::apply(&mut state, m);
            (state, fx)
        }
    }
}
