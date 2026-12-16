//! The tutorial's progress: the counts a step compares, whether its goal is met, and the step showing.

use studyfrog_core::event::EventKind;

use crate::state::State;

use super::{FIRST_STEPS, Facts, Goal, Step, Tutorial};

/// The counts in `state` now.
pub fn facts(state: &State) -> Facts {
    let (stacks, items) = state.vault.as_ref().map_or((0, 0), |v| {
        let o = &v.overview;
        let items = o.stacks.iter().map(|s| s.notes + s.cards + s.questions);
        (o.stacks.len(), items.sum::<usize>() + o.inbox_items)
    });
    let ratings = state.rehearse.run.as_ref().map_or((None, 0), |r| {
        let rated = r
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::ItemRated(_)));
        (Some(r.session.run.uid), rated.count())
    });
    let sessions = state.planner.loaded.then_some(state.planner.sessions.len());
    Facts {
        stacks,
        items,
        ratings,
        sessions,
    }
}

/// Whether `goal` is reached between `start` and `now`.
pub fn met(goal: Goal, start: &Facts, now: &Facts) -> bool {
    match goal {
        Goal::Stack => now.stacks > start.stacks,
        Goal::Item => now.items > start.items,
        Goal::Rating => {
            let (run, n) = now.ratings;
            n > 0 && (run != start.ratings.0 || n > start.ratings.1)
        }
        Goal::Session => matches!((start.sessions, now.sessions), (Some(a), Some(b)) if b > a),
    }
}

/// The step showing, if a tutorial is under way.
pub fn current(state: &State) -> Option<(&Tutorial, &'static Step)> {
    let t = state.help.tutorial.as_ref()?;
    FIRST_STEPS.get(t.step).map(|s| (t, s))
}

/// After every update: mark the step done when its goal is reached, and take the session count as the
/// start once the calendar has been read.
pub fn sync(state: &mut State) {
    let Some((t, step)) = current(state) else {
        return;
    };
    let now = facts(state);
    let mut t = t.clone();
    if t.start.sessions.is_none() {
        t.start.sessions = now.sessions;
    }
    t.done = t.done || met(step.goal, &t.start, &now);
    state.help.tutorial = Some(t);
}

/// Whether the tour card shows on Home: a vault is open and the user has not started or declined the tour.
pub fn offered(state: &State) -> bool {
    state.vault.is_some() && !state.app.tutorial_offered
}
