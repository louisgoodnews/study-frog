//! Converting the item on screen to the other format during a run (STORY-0329). The engine presents the item as the
//! other format; the conversion is logged with the run, and the run goes on with the same item.

use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input};
use studyfrog_rehearsal::session::current_item;
use studyfrog_rehearsal::step::step;
use studyfrog_service::rehearse::step_context;

use crate::effect::{Effect, EffectRehearsal};
use crate::run_state::{RunView, engine_ms};
use crate::state::State;

/// The format the item is presented in now: its conversion in this run, else its own format.
pub(crate) fn presented(run: &RunView, item: Uid) -> Option<FitFormat> {
    run.session
        .fit
        .get(&item)
        .copied()
        .or_else(|| run.content.get(&item).and_then(|c| c.fit))
}

/// Present the item on screen as `to`, in place. The engine refuses a conversion after the answer is revealed, in an
/// exam, or while paused; a refused conversion changes nothing and logs nothing.
pub(crate) fn convert_in_place(state: &mut State, to: FitFormat) -> Vec<Effect> {
    let Some(mut run) = state.rehearse.run.take() else {
        return Vec::new();
    };
    let t_ms = engine_ms(state.now, run.started_time, run.session.last_t_ms);
    let target = current_item(&run.session)
        .and_then(|item| presented(&run, item).filter(|from| *from != to).map(|from| (item, from)));
    let effects = match target {
        Some((item, from)) => convert_item(&mut run, item, from, to, t_ms),
        None => Vec::new(),
    };
    state.rehearse.run = Some(run);
    effects
}

/// Feed the conversion to the engine. A refused one leaves nothing to log.
fn convert_item(run: &mut RunView, item: Uid, from: FitFormat, to: FitFormat, t_ms: u32) -> Vec<Effect> {
    let Ok(out) = step(&mut run.session, Input { t_ms, action: Action::Convert(to) }) else {
        return Vec::new();
    };
    let mut effects = vec![Effect::Rehearsal(EffectRehearsal::LogConversion {
        item,
        run: run.session.run.uid,
        from,
        to,
    })];
    if !out.events.is_empty() {
        run.events.extend(out.events.iter().cloned());
        effects.push(Effect::Rehearsal(EffectRehearsal::RecordStep {
            ctx: step_context(&run.session),
            out,
        }));
    }
    effects
}
