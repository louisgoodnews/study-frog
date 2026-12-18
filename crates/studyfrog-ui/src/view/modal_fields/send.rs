use super::*;

/// Pushes a modal message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// A stack's optional due date and the reminders before it.
pub(in super::super) fn due_fields(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(t) = date_field(ui, "Due date (optional)", &f.due, today_of(state)) {
        send(out, ModalMsg::Edit(Field::Due, t));
    }
    if f.due.trim().is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Remind me:");
        for (minutes, label) in REMINDER_CHOICES {
            if ui
                .selectable_label(f.reminders.contains(&minutes), label)
                .clicked()
            {
                send(out, ModalMsg::ToggleReminder(minutes));
            }
        }
    });
}

/// Draws the picker that chooses the parent stack of a new item.
pub(in super::super) fn parent_picker(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let stacks = state
        .vault
        .as_ref()
        .map(|v| stack_labels(&v.overview))
        .unwrap_or_default();
    let optional_parent = f.kind == NewKind::Stack || f.kind == NewKind::Note;
    if stacks.is_empty() && !optional_parent {
        ui.colored_label(crate::theme::palette_of(ui).warning, "There is no stack yet. Every card and question lives in a stack: create a stack first.");
        return;
    }
    let none = if f.kind == NewKind::Note {
        "None (Vault root)"
    } else {
        "None (top level)"
    };
    let current = f
        .parent
        .as_ref()
        .and_then(|p| stacks.iter().find(|(folder, _)| folder == p))
        .map_or(none.to_owned(), |(_, label)| label.clone());
    let label = if optional_parent {
        "Inside stack (optional)"
    } else {
        "Parent stack"
    };
    let picker = ComboBox::from_id_salt("parent-stack")
        .selected_text(current)
        .width(220.0)
        .show_ui(ui, |ui| {
            if optional_parent && ui.selectable_label(f.parent.is_none(), none).clicked() {
                send(out, ModalMsg::SetParent(None));
            }
            for (folder, label) in &stacks {
                if ui
                    .selectable_label(f.parent.as_deref() == Some(folder), label)
                    .clicked()
                {
                    send(out, ModalMsg::SetParent(Some(folder.clone())));
                }
            }
        });
    picker
        .response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, label));
}

/// Draws the picker for the extra stacks a new item also belongs to, shown for items but not for stacks.
pub(in super::super) fn also_in_picker(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if f.kind == NewKind::Stack {
        return;
    }
    let stacks = state
        .vault
        .as_ref()
        .map(|v| stack_labels(&v.overview))
        .unwrap_or_default();
    let none = "Also in: none";
    let current = f
        .also_in
        .as_ref()
        .and_then(|p| stacks.iter().find(|(folder, _)| folder == p))
        .map_or(none.to_owned(), |(_, label)| format!("Also in: {label}"));
    let picker = ComboBox::from_id_salt("also-in-stack")
        .selected_text(current)
        .width(180.0)
        .show_ui(ui, |ui| {
            if ui.selectable_label(f.also_in.is_none(), none).clicked() {
                send(out, ModalMsg::SetAlsoIn(None));
            }
            for (folder, label) in &stacks {
                if f.parent.as_deref() != Some(folder)
                    && ui
                        .selectable_label(f.also_in.as_deref() == Some(folder), label)
                        .clicked()
                {
                    send(out, ModalMsg::SetAlsoIn(Some(folder.clone())));
                }
            }
        });
    picker
        .response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Also in (optional)"));
}

/// The difficulty levels offered when creating an item, from easy to difficult.
pub(in super::super) const DIFFICULTIES: [studyfrog_core::event::Difficulty; 3] = [
    studyfrog_core::event::Difficulty::Easy,
    studyfrog_core::event::Difficulty::Medium,
    studyfrog_core::event::Difficulty::Difficult,
];

/// Draws a labelled row of radio choices and returns the option the user picked, if any.
pub(in super::super) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    (current, options): (T, &[(T, &str)]),
) -> Option<T> {
    let shown = options
        .iter()
        .find(|(v, _)| *v == current)
        .map_or("", |(_, n)| *n);
    let mut picked = None;
    ComboBox::from_label(label)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            for (v, name) in options {
                if ui.selectable_label(current == *v, *name).clicked() {
                    picked = Some(*v);
                }
            }
        });
    picked
}
