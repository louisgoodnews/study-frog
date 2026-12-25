//! The move submenu of the stack overflow menu: moves a stack under another one, or to the top level.
use super::super::*;
use crate::model::ui_language::{label, label_args};

/// The Move stack submenu: makes the stack standalone, or moves it under another stack.
pub(super) fn move_stack_menu(
    state: &State,
    stack: &StackRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    let targets: Vec<_> = vault
        .overview
        .stacks
        .iter()
        .filter(|s| {
            s.folder != stack.folder
                && !studyfrog_service::folder_ops::is_subpath_or_equal(&stack.folder, &s.folder)
                && Some(s.folder.as_str()) != stack.parent.as_deref()
        })
        .collect();
    if stack.parent.is_none() && targets.is_empty() {
        return;
    }
    ui.menu_button(label(lang, "ui-items-more-move"), |ui| {
        if stack.parent.is_some()
            && ui
                .button(label(lang, "ui-items-more-move-standalone"))
                .on_hover_text(label(lang, "ui-items-more-move-standalone-hint"))
                .clicked()
        {
            send(
                out,
                StackViewMsg::MoveStack(stack.folder.clone(), String::new()),
            );
            ui.close();
        }
        for s in targets {
            let text = label_args(lang, "ui-items-more-move-under", &[("title", &s.title)]);
            if ui
                .button(text)
                .on_hover_text(label(lang, "ui-items-more-move-under-hint"))
                .clicked()
            {
                send(
                    out,
                    StackViewMsg::MoveStack(stack.folder.clone(), s.folder.clone()),
                );
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "ui-items-more-move-hint"));
}
