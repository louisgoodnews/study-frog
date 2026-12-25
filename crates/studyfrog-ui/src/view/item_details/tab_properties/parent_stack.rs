//! The parent stack row of a stack's Properties tab: a menu that moves the stack under another one.
use eframe::egui::{self, Role, WidgetInfo};
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;

/// The parent stack menu of a stack: it names the current parent and offers the others, or none.
pub(super) fn parent_stack_row(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !matches!(e.doc, Doc::Stack(_)) {
        return;
    }
    let Some(vault) = &state.vault else { return };
    let folder = e.path.rsplit_once('/').map_or("", |(f, _)| f);
    let Some(stack) = vault.overview.stacks.iter().find(|s| s.folder == folder) else {
        return;
    };
    let lang = &state.lang;
    let current = stack
        .parent
        .as_deref()
        .and_then(|p| vault.overview.stacks.iter().find(|s| s.folder == p))
        .map_or_else(
            || label(lang, "ui-items-props-parent-none").into_owned(),
            |s| s.title.clone(),
        );
    ui.label(label(lang, "ui-items-props-parent-label"));
    let r = ui.menu_button(&current, |ui| {
        if stack.parent.is_some()
            && ui
                .button(label(lang, "ui-items-props-parent-none"))
                .on_hover_text(label(lang, "ui-items-props-parent-none-hint"))
                .clicked()
        {
            out.push(Msg::Library(crate::library_ui::LibraryMsg::Stack(
                crate::stack_view_ui::StackViewMsg::MoveStack(stack.folder.clone(), String::new()),
            )));
            ui.close();
        }
        for s in &vault.overview.stacks {
            if s.folder == stack.folder
                || studyfrog_service::folder_ops::is_subpath_or_equal(&stack.folder, &s.folder)
                || Some(s.folder.as_str()) == stack.parent.as_deref()
            {
                continue;
            }
            if ui
                .button(&s.title)
                .on_hover_text(label(lang, "ui-items-props-parent-move-hint"))
                .clicked()
            {
                out.push(Msg::Library(crate::library_ui::LibraryMsg::Stack(
                    crate::stack_view_ui::StackViewMsg::MoveStack(
                        stack.folder.clone(),
                        s.folder.clone(),
                    ),
                )));
                ui.close();
            }
        }
    });
    let a11y = label_args(lang, "ui-items-props-parent-a11y", &[("current", &current)]);
    r.response
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, a11y.clone()));
}
