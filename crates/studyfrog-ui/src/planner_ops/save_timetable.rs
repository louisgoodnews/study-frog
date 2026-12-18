use super::*;

/// Save timetable entry from form.
pub fn save_timetable(state: &mut State) -> Vec<Effect> {
    let Some(form) = &state.planner.timetable_form else {
        return Vec::new();
    };
    match timetable_from_form(form) {
        Ok(entry) => vec![Effect::Planner(EffectPlanner::SaveTimetable(entry))],
        Err(e) => {
            let planner = Planner {
                timetable_error: Some(e),
                ..(*state.planner).clone()
            };
            with(state, planner)
        }
    }
}

/// Handle result of sessions save or delete.
pub fn changed(state: &mut State, result: Result<Vec<Session>, String>) -> Vec<Effect> {
    match result {
        Ok(sessions) => {
            let p = Planner {
                form: None,
                form_error: None,
                ..(*state.planner).clone()
            };
            with(state, with_sessions(p, sessions))
        }
        Err(e) if state.planner.form.is_some() => {
            let planner = Planner {
                form_error: Some(e),
                ..(*state.planner).clone()
            };
            with(state, planner)
        }
        Err(e) => failed(state, e),
    }
}
