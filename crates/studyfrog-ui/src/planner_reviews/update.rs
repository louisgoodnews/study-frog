//! The planned reviews' update: the messages applied to the state, and showing or hiding them.

use studyfrog_core::civil::{date_from_days, format_date};

use crate::effect::{Effect, EffectVault};
use crate::state::{NoticeKind, State};
use super::actions::{confirm, moved, notice, open_stack};
use super::load::reload;
use super::move_to::move_to;
use super::types::{MoveForm, ReviewEffect, ReviewMsg};

/// Handle a message about the planned reviews. Every change is applied in place by [`apply`].
pub fn update(state: &mut State, msg: ReviewMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies a message about the planned reviews to the state and returns its effects.
fn apply(state: &mut State, msg: ReviewMsg) -> Vec<Effect> {
    match msg {
        ReviewMsg::Loaded(Ok(reviews)) => {
            state.planner.reviews = reviews;
            Vec::new()
        }
        ReviewMsg::Loaded(Err(e)) => {
            notice(state, NoticeKind::Error, e);
            Vec::new()
        }
        ReviewMsg::OpenMove(stack, day) => {
            let text = format_date(date_from_days(day));
            state.planner.moving = Some(MoveForm { stack, day, text });
            Vec::new()
        }
        ReviewMsg::MoveText(text) => {
            if let Some(form) = &mut state.planner.moving {
                form.text = text;
            }
            Vec::new()
        }
        ReviewMsg::Confirm => confirm(state),
        ReviewMsg::Cancel => {
            state.planner.moving = None;
            Vec::new()
        }
        ReviewMsg::Drop { stack, from, to } => move_to(state, stack, from, to),
        ReviewMsg::Moved(result) => moved(state, result),
        ReviewMsg::Undo => match state.planner.undo.take() {
            Some(undo) => vec![Effect::Reviews(ReviewEffect::Undo(undo))],
            None => Vec::new(),
        },
        ReviewMsg::Undone(Ok(())) => {
            notice(state, NoticeKind::Info, "Move undone.".to_owned());
            state.library.stale = true;
            reload(state)
        }
        ReviewMsg::Undone(Err(e)) => {
            notice(state, NoticeKind::Error, format!("Could not undo: {e}"));
            Vec::new()
        }
        ReviewMsg::OpenStack(stack) => open_stack(state, stack),
        ReviewMsg::Show(on) => show(state, on),
    }
}

/// Show or hide the planned reviews, saving the setting, and clear them when hidden.
fn show(state: &mut State, on: bool) -> Vec<Effect> {
    state.app = studyfrog_core::settings::AppSettings {
        calendar_reviews_off: !on,
        ..state.app.clone()
    };
    let mut effects = vec![Effect::Vault(EffectVault::SaveAppSettings(
        state.app.clone(),
    ))];
    if on {
        effects.extend(reload(state));
    } else {
        state.planner.reviews.clear();
    }
    effects
}
