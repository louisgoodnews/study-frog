//! The keyboard of the rehearsal screen: the keys of a live run, and the few an exam answers to.

use eframe::egui::{self, Key};
use studyfrog_core::run::RunState;
use studyfrog_rehearsal::input::Action;

use super::act;
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::run_update::{awaiting_rating, awaiting_reveal};
use crate::view::run_card::{MARKS, RATINGS};

/// The keys of a live run: reveal, skip, mark, rate, pause, stop and edit.
pub(super) fn shortcuts(run: &RunView, ui: &egui::Ui, out: &mut Vec<Msg>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let pressed = |k: Key| ui.input(|i| i.key_pressed(k));
    if pressed(Key::C) {
        out.push(Msg::RehearsalEdit(
            crate::rehearsal_edit::RehearsalEditMsg::ToggleComments,
        ));
    }
    crate::view::run_card::choice::keys(run, ui, out);
    if crate::exam_ui::is_exam(run) {
        return exam_shortcuts(run, &pressed, out);
    }
    let edit_pressed = ui.input(|i| {
        (i.key_pressed(Key::E) && (i.modifiers.command || i.modifiers.ctrl))
            || i.key_pressed(Key::F2)
    });
    if edit_pressed && let Some(uid) = studyfrog_rehearsal::session::current_item(&run.session) {
        out.push(Msg::RehearsalEdit(
            crate::rehearsal_edit::RehearsalEditMsg::Open(uid),
        ));
    }
    let choosing = crate::view::run_card::choice::pending(run);
    if awaiting_reveal(run) && pressed(Key::Space) && !choosing {
        act(out, Action::Flip);
    }
    if awaiting_reveal(run) && pressed(Key::S) {
        act(out, Action::Skip);
    }
    for (difficulty, _, key) in MARKS {
        if (awaiting_reveal(run) || awaiting_rating(run)) && pressed(key) {
            act(out, Action::Mark(difficulty));
        }
    }
    for (rating, _, key) in RATINGS {
        if awaiting_rating(run) && pressed(key) {
            act(out, Action::Rate(rating));
        }
    }
    if pressed(Key::P) {
        let paused = run.session.run.state == RunState::Paused;
        act(
            out,
            if paused {
                Action::Resume
            } else {
                Action::Pause
            },
        );
    }
    if pressed(Key::Escape) {
        act(out, Action::Abort);
    }
}

/// An exam answers to P (pause and resume) and C (comments drawer) only: no reveal, skip, marks or ratings, and Esc does not stop it.
fn exam_shortcuts(run: &RunView, pressed: &dyn Fn(Key) -> bool, out: &mut Vec<Msg>) {
    if pressed(Key::C) {
        out.push(Msg::RehearsalEdit(
            crate::rehearsal_edit::RehearsalEditMsg::ToggleComments,
        ));
    }
    if pressed(Key::P) {
        let paused = run.session.run.state == RunState::Paused;
        act(
            out,
            if paused {
                Action::Resume
            } else {
                Action::Pause
            },
        );
    }
}
