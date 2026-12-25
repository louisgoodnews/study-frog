//! Applying a stack-view message to the state: the tabs, the folder and the stack list.

use super::{StackViewMsg, notice, open_folder, select, stack_moved};
use crate::effect::Effect;
use crate::library_bulk::LibraryEffect;
use crate::model::ui_language::label_args;
use crate::stack_goals::Goals;
use crate::stack_tabs::{TABS, tab_of};
use crate::state::{NoticeKind, State};

/// Applies a message of the stack page to the state and returns its effects.
pub(super) fn apply(state: &mut State, msg: StackViewMsg) -> Vec<Effect> {
    match msg {
        StackViewMsg::Select(tab) => select(state, tab),
        StackViewMsg::Step(by) => {
            let at = open_folder(state).map_or(0, |f| {
                TABS.iter()
                    .position(|(t, _, _)| *t == tab_of(&state.app, f))
                    .unwrap_or(0)
            });
            let next = (at as i32 + by).rem_euclid(TABS.len() as i32) as usize;
            select(state, TABS[next].0)
        }
        StackViewMsg::Loaded(folder, generation, Ok(summary)) => {
            state.library.stack_view.loading = None;
            state.library.stack_view.summary = Some((folder, generation, summary));
            Vec::new()
        }
        StackViewMsg::Loaded(_, _, Err(e)) => {
            state.library.stack_view.loading = None;
            let text = label_args(
                &state.lang,
                "ui-items-summary-load-failed",
                &[("error", &e)],
            );
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
        StackViewMsg::GoalsLoaded(folder, Ok(text)) => {
            let goals = Goals {
                folder,
                saved: text.clone(),
                draft: text,
                saving: false,
            };
            state.library.stack_view.goals = Some(goals);
            Vec::new()
        }
        StackViewMsg::GoalsLoaded(_, Err(e)) => {
            let text = label_args(&state.lang, "ui-items-goals-load-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
        StackViewMsg::GoalsEdited(text) => {
            if let Some(g) = &mut state.library.stack_view.goals {
                g.draft = text;
            }
            Vec::new()
        }
        StackViewMsg::Zoom(zoom) => {
            state.library.stack_view.zoom = zoom;
            Vec::new()
        }
        StackViewMsg::SetStatus(uid, status) => {
            vec![Effect::Library(LibraryEffect::SetStatus(uid, status))]
        }
        StackViewMsg::StatusSet(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            crate::browse::reload(&state.browser.selection)
        }
        StackViewMsg::StatusSet(Err(e)) => {
            let text = label_args(&state.lang, "ui-items-status-set-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            Vec::new()
        }
        StackViewMsg::MoveStack(src, dst) => {
            vec![Effect::Library(LibraryEffect::MoveStack(src, dst))]
        }
        StackViewMsg::Moved(result) => stack_moved(state, result),
        StackViewMsg::GoalsSave | StackViewMsg::GoalsSaved(_) => Vec::new(), // handled by update
        StackViewMsg::Presentation(_) | StackViewMsg::FormatSwitch(_) => Vec::new(), // handled by update
    }
}
