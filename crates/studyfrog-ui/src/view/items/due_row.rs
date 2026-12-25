use super::*;
use crate::model::ui_language::{label, label_args};

/// The stack's due date and the button to set or change it.
pub(in super::super) fn due_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (Selection::Stack(open), Some(vault)) = (&state.browser.selection, &state.vault) else {
        return;
    };
    let Some(stack) = vault.overview.stacks.iter().find(|s| s.folder == *open) else {
        return;
    };
    let deadline = deadline_of(&state.planner.sessions, stack.uid);
    let weak = palette_of(ui).text_weak;
    let lang = &state.lang;
    ui.horizontal(|ui| {
        let (text, button) = match deadline {
            Some(s) => (
                label_args(
                    lang,
                    "ui-items-due-date",
                    &[("date", &format_date(s.start.date))],
                ),
                label(lang, "ui-items-due-change"),
            ),
            None => (
                label(lang, "ui-items-due-none").into_owned(),
                label(lang, "ui-items-due-set"),
            ),
        };
        ui.label(RichText::new(text).color(weak));
        if ui
            .small_button(button)
            .on_hover_text(label(lang, "ui-items-due-hint"))
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::StackDeadline(stack.uid)));
        }
        if ui
            .small_button(label(lang, "ui-items-due-edit-stack"))
            .on_hover_text(label(lang, "ui-items-due-edit-stack-hint"))
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::OpenItem(stack.uid)));
        }
    });
}

/// Buttons for the stacks inside the open stack.
pub(in super::super) fn child_stacks(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (Selection::Stack(open), Some(vault)) = (&state.browser.selection, &state.vault) else {
        return;
    };
    let children: Vec<_> = vault
        .overview
        .stacks
        .iter()
        .filter(|s| s.parent.as_deref() == Some(open.as_str()))
        .collect();
    if children.is_empty() {
        return;
    }
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        ui.weak(label(lang, "ui-items-child-stacks"));
        for c in children {
            if ui
                .button(&c.title)
                .on_hover_text(label(lang, "ui-items-open-substack-hint"))
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                    c.folder.clone(),
                ))));
            }
        }
    });
}
