//! The engine's shell in place: one action is fed to `step` and the run is started. The state is changed in
//! place, and the effects are returned.
use studyfrog_core::settings::AnswerEngine;
use studyfrog_rehearsal::input::{Action, Input};
use studyfrog_rehearsal::learn_graph::LearnGraph;
use studyfrog_rehearsal::session::{current_item, session_new};
use studyfrog_rehearsal::step::step;
use studyfrog_service::rehearse::step_context;

use super::is_over;
use super::timing::rating_timing;
use crate::effect::{Effect, EffectRehearsal, EffectReports};
use crate::msg::rehearsal::StartedRun;
use crate::run_state::{LOOKAHEAD, RunView, engine_ms, run_view_new};
use crate::setup::case::run::exam_choice;
use crate::state::State;

/// Feed one action to the engine, in place. Actions the engine refuses (a rating before the answer is
/// revealed, a second flip, ...) are ignored: they are stray key presses, not errors.
pub(crate) fn act_in_place(state: &mut State, action: Action) -> Vec<Effect> {
    if let Action::Convert(to) = action {
        return super::convert::convert_in_place(state, to);
    }
    let Some(mut run) = state.rehearse.run.take() else {
        return Vec::new();
    };
    let t_ms = engine_ms(state.now, run.started_time, run.session.last_t_ms);
    let rated_item = current_item(&run.session);
    // Read before a rating clears the typed answer: the score is the item's semantic judgement.
    let judged = run.scored.as_ref().map(|s| s.score.value);
    let clears_answer = matches!(action, Action::Rate(_) | Action::Skip)
        || (crate::exam_ui::is_exam(&run) && matches!(action, Action::SubmitAnswer(_)));
    let mut effects = Vec::new();
    // An exam's case is graded by its choice (as answer mode grades it), not by comparing the text.
    let choice = match action {
        Action::SubmitAnswer(_) => exam_choice::exam_choice_score(&run),
        _ => None,
    };
    let submitted = match &action {
        Action::SubmitAnswer(text) if choice.is_none() => current_item(&run.session).map(|item| {
            Effect::Answer(crate::run_state::AnswerEffect::Score {
                run: run.session.run.uid,
                item,
                answer: (
                    text.clone(),
                    run.content.get(&item).and_then(|c| c.expected.clone()),
                ),
                words_only: state.app.answer_engine == AnswerEngine::Words,
            })
        }),
        _ => None,
    };
    if let Ok(out) = step(&mut run.session, Input { t_ms, action }) {
        let dwell = out.dwell_ms;
        effects.extend(submitted);
        if let Some((item, scored)) = choice {
            effects.push(exam_choice::record_choice(&mut run, item, scored));
        }
        run.events.extend(out.events.iter().cloned());
        run.latencies.extend(out.latency);
        if clears_answer {
            run.answer.clear();
            run.case_run = Default::default();
            run.scored = None;
        }
        effects.extend(prefetch(&mut run));
        if is_over(&run) {
            effects.push(Effect::Reports(EffectReports::CheckAchievements));
            if crate::exam_ui::is_exam(&run) {
                effects.extend(crate::exam_ui::load_rest(&mut run));
            }
            if run.diary_prompt.is_none() {
                run.diary_prompt = Some(crate::diary_prompt::prompt_new(state, &run));
            }
        }
        let mut ctx = step_context(&run.session);
        ctx.timing = rated_item.and_then(|item| rating_timing(&run, item, (dwell, judged)));
        effects.push(Effect::Rehearsal(EffectRehearsal::RecordStep { ctx, out }));
        // After the last step is recorded, so the suggestion reads the final first try.
        if is_over(&run) {
            effects.push(Effect::Reports(EffectReports::RunFormatSuggestion(run.session.run.uid)));
        }
        // Graded after the finish is recorded, so the worker reads the exam as finished.
        if is_over(&run) && crate::exam_ui::is_exam(&run) {
            effects.extend(crate::exam_ui::grade_when_ready(&mut run));
        }
    }
    state.rehearse.run = Some(run);
    effects
}

/// Request the content of the current item and the next few that are not loaded yet.
fn prefetch(run: &mut RunView) -> Vec<Effect> {
    let upcoming: Vec<_> = run
        .session
        .queue
        .iter()
        .skip(run.session.cursor)
        .take(LOOKAHEAD)
        .copied()
        .collect();
    upcoming
        .into_iter()
        .filter(|uid| run.requested.insert(*uid))
        .map(|u| Effect::Rehearsal(EffectRehearsal::LoadItem(u)))
        .collect()
}

/// Show a new run and start it, in place. A custom learn-mode run carries its graph, which decides its queue.
/// `formats` are the presented formats of an opt-in comparison (STORY-0260); empty when the run compares nothing.
pub(crate) fn begin_run_in_place(
    state: &mut State,
    started: StartedRun,
    learn: Option<LearnGraph>,
) -> Vec<Effect> {
    state.rehearse.starting = false;
    // A new run takes the page back from a memory game that was left on screen.
    state.rehearse.memory = None;
    let mut session = session_new(started.run);
    session.learn = learn.map(studyfrog_rehearsal::learn_path::new_path);
    session.formats = started.formats;
    let mut view = run_view_new(session, state.now);
    view.reading =
        studyfrog_rehearsal::reading::reading_params(state.app.reading_wpm, &state.app.reading);
    state.rehearse.run = Some(view);
    state.chrome.zen = None; // a new run follows the Zen setting again
    act_in_place(state, Action::Start)
}
