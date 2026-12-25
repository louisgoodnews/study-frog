//! The menu that adds an item to another stack on the item page.
use eframe::egui::{self, Role, WidgetInfo};
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::overview::StackRow;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{EditAction, Msg, MsgEditor};

/// Draws the menu that adds the item to another stack, listing the stacks it is not yet in, or nothing when there are none.
pub(super) fn add_menu(
    lang: &LangState,
    stacks: &[StackRow],
    primary: Option<&StackRow>,
    refs: &[String],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let primary_folder = primary.map(|s| s.folder.as_str());
    let available: Vec<_> = stacks
        .iter()
        .filter(|s| {
            Some(s.folder.as_str()) != primary_folder && !refs.contains(&format_ulid(s.uid))
        })
        .collect();

    if available.is_empty() {
        return;
    }

    ui.menu_button(label(lang, "ui-items-stacks-add-menu"), |ui| {
        for s in available {
            let a11y = label_args(lang, "ui-items-stacks-add-a11y", &[("title", &s.title)]);
            let r = ui
                .button(&s.title)
                .on_hover_text(label(lang, "ui-items-stacks-add-item-hint"));
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, a11y.clone()));
            if r.clicked() {
                out.push(Msg::Editor(MsgEditor::Edit(EditAction::AddReference(
                    format_ulid(s.uid),
                ))));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "ui-items-stacks-add-menu-hint"));
}
