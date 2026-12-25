//! The planned reviews' update: the messages applied to the state, and showing or hiding them.

use studyfrog_core::civil::{date_from_days, format_date};

use super::actions::{confirm, moved, notice, open_stack};
use super::load::reload;
use super::move_to::move_to;
use super::types::{MoveForm, ReviewEffect, ReviewMsg};
use crate::effect::{Effect, EffectVault};
use crate::model::ui_language::{label, label_args};
use crate::state::{NoticeKind, State};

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
            let text = label(&state.lang, "calendar-reviews-undone").into_owned();
            notice(state, NoticeKind::Info, text);
            state.library.stale = true;
            reload(state)
        }
        ReviewMsg::Undone(Err(e)) => {
            let text = label_args(&state.lang, "library-bulk-undo-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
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
