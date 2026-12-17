//! The FrogCanvas screen's loading and saving (STORY-0256): which stack opens, what a read or a save changes, and
//! the notice for a save that failed. Pure: the reads and writes are effects that the executor performs.

use studyfrog_graph::canvas::CanvasDoc;

use crate::canvas_types::{
    CanvasEffect, CanvasState, CanvasStatus, new_canvas_state, new_status_canvas,
};
use crate::canvas_ui::end_drag;
use crate::effect::Effect;
use crate::history::Place;
use crate::notify;
use crate::notify_types::NotifyTarget;
use crate::state::{NoticeKind, Screen, State};

/// The Canvas screen was opened. A layout that has not been saved yet is saved again; otherwise the stack used
/// last is loaded.
pub fn enter(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = enter_in_place(&mut state);
    (state, fx)
}

/// [`enter`] applied in place.
pub(crate) fn enter_in_place(state: &mut State) -> Vec<Effect> {
    match state
        .canvas
        .as_ref()
        .filter(|c| c.dirty && c.status == CanvasStatus::Ready)
    {
        Some(canvas) => vec![save_effect(canvas)],
        None => vec![Effect::Canvas(CanvasEffect::Open {
            preferred: last_stack(state),
            stacks: stack_folders(state),
        })],
    }
}

/// The stack folder the user was in most recently, from the history.
fn last_stack(state: &State) -> Option<String> {
    state.history.entries.iter().rev().find_map(|p| match p {
        Place::Stack(folder) => Some(folder.clone()),
        _ => None,
    })
}

/// Lists the folder of every stack in the vault overview, or nothing when no vault is open.
fn stack_folders(state: &State) -> Vec<String> {
    state
        .vault
        .as_ref()
        .map(|v| v.overview.stacks.iter().map(|s| s.folder.clone()).collect())
        .unwrap_or_default()
}

/// Builds the effect that saves the canvas document of its stack.
fn save_effect(canvas: &CanvasState) -> Effect {
    Effect::Canvas(CanvasEffect::Save {
        stack: canvas.stack_path.clone(),
        doc: canvas.doc.clone(),
    })
}

/// A stack's canvas was read. An open layout with unsaved edits is kept, so that no edit is lost.
pub fn loaded(
    state: &mut State,
    stack: String,
    result: Result<Option<CanvasDoc>, String>,
) -> Vec<Effect> {
    if state.canvas.as_ref().is_some_and(|c| c.dirty) {
        return Vec::new();
    }
    state.canvas = Some(match result {
        Ok(Some(doc)) => new_canvas_state(doc, stack),
        Ok(None) => new_status_canvas(stack, CanvasStatus::Absent),
        Err(text) => new_status_canvas(stack, CanvasStatus::Unreadable(text)),
    });
    Vec::new()
}

/// A completed edit (a node added, deleted or linked) is saved at once.
pub fn edited(state: &State) -> Vec<Effect> {
    state
        .canvas
        .as_ref()
        .filter(|c| c.dirty && c.status == CanvasStatus::Ready)
        .map(save_effect)
        .into_iter()
        .collect()
}

/// The drag of a node ended: a moved node is saved once, here, and not on every frame of the drag.
pub fn drag_end(state: &mut State) -> Vec<Effect> {
    let fx = state
        .canvas
        .as_ref()
        .filter(|c| c.dragging.is_some() && c.dirty && c.status == CanvasStatus::Ready)
        .map(save_effect)
        .into_iter()
        .collect();
    if let Some(canvas) = &mut state.canvas {
        end_drag(canvas);
    }
    fx
}

/// A save finished. Success clears the unsaved mark; a failure is reported and the layout stays as it is.
pub fn saved(state: &mut State, stack: &str, result: Result<(), String>) -> Vec<Effect> {
    match result {
        Ok(()) => {
            if let Some(canvas) = state.canvas.as_mut().filter(|c| c.stack_path == stack) {
                canvas.dirty = false;
            }
            Vec::new()
        }
        Err(text) => {
            let message = format!(
                "The canvas of {stack} could not be saved: {text}. The layout is kept; the next edit tries again."
            );
            notify::push_in_place(
                state,
                (NoticeKind::Error, message),
                Some(NotifyTarget::Screen(Screen::Canvas)),
            )
        }
    }
}
