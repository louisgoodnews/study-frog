//! The keyboard shortcuts of the end-of-run screen.

use super::*;

/// Handles the keys of the end-of-run screen: Escape, Space and Enter, which skip the diary prompt or leave the run.
pub(crate) fn shortcuts(run: &RunView, ui: &egui::Ui, out: &mut Vec<Msg>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let pressed = |k: egui::Key| ui.input(|i| i.key_pressed(k));
    if pressed(egui::Key::Escape) {
        let active = run
            .diary_prompt
            .as_ref()
            .is_none_or(|p| !p.skipped && !p.saved);
        if active {
            out.push(Msg::Diary(crate::diary_msg::DiaryMsg::PromptSkip));
        } else {
            out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
        }
    }
    if pressed(egui::Key::Space) {
        out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
    }
    if pressed(egui::Key::Enter) {
        let active = run
            .diary_prompt
            .as_ref()
            .is_none_or(|p| !p.skipped && !p.saved);
        if active {
            out.push(Msg::Diary(crate::diary_msg::DiaryMsg::PromptSubmit));
        }
    }
}
