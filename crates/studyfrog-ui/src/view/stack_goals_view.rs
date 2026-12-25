//! The Goals tab: the stack's goals as a Markdown bullet list, edited in place and saved to the stack's file.

use eframe::egui;

use crate::library_ui::LibraryMsg;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::stack_view_ui::StackViewMsg;
use crate::state::State;
use crate::view::md_editor::{Mode, md_editor};

/// Pushes a stack message, wrapped as a library message, onto the output.
fn send(out: &mut Vec<Msg>, m: StackViewMsg) {
    out.push(Msg::Library(LibraryMsg::Stack(m)));
}

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let Some(g) = state
        .library
        .stack_view
        .goals
        .as_ref()
        .filter(|g| g.folder == folder)
    else {
        ui.label(label(lang, "ui-items-goals-loading"));
        return;
    };
    ui.weak(label(lang, "ui-items-goals-prompt"));
    let editor_label = label(lang, "ui-items-goals-editor-label");
    if let Some(text) = md_editor(ui, &editor_label, &g.draft, (8, Mode::Write), None, out) {
        send(out, StackViewMsg::GoalsEdited(text));
    }
    let dirty = g.draft != g.saved;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                dirty && !g.saving,
                egui::Button::new(label(lang, "ui-items-goals-save")),
            )
            .on_hover_text(label(lang, "ui-items-goals-save-hint"))
            .clicked()
        {
            send(out, StackViewMsg::GoalsSave);
        }
        if dirty
            && ui
                .button(label(lang, "ui-items-goals-discard"))
                .on_hover_text(label(lang, "ui-items-goals-discard-hint"))
                .clicked()
        {
            send(out, StackViewMsg::GoalsEdited(g.saved.clone()));
        }
        if dirty {
            ui.weak(label(lang, "ui-items-goals-unsaved"));
        }
    });
}
