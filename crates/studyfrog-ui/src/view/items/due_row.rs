use super::*;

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
    ui.horizontal(|ui| {
        let (text, button) = match deadline {
            Some(s) => (
                format!("Due {}", format_date(s.start.date)),
                "Change due date",
            ),
            None => ("No due date".to_owned(), "Set due date"),
        };
        ui.label(RichText::new(text).color(weak));
        if ui
            .small_button(button)
            .on_hover_text("Shows or sets the deadline of this stack.")
            .clicked()
        {
            out.push(Msg::Plan(PlanMsg::StackDeadline(stack.uid)));
        }
        if ui
            .small_button("Edit stack")
            .on_hover_text("Opens the stack's settings to change them.")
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
    ui.horizontal_wrapped(|ui| {
        ui.weak("Stacks inside:");
        for c in children {
            if ui
                .button(&c.title)
                .on_hover_text("Opens this sub-stack.")
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                    c.folder.clone(),
                ))));
            }
        }
    });
}
