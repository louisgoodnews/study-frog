//! The choice rows of the session form: the kind, the reminders and the stack picker.

use super::*;

/// The row of event kinds, one selected, that queues a kind change.
pub(super) fn kind_row(f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        for kind in EVENT_KINDS {
            let name = event_kind_name(kind);
            if ui.selectable_label(f.kind == kind, name).clicked() {
                edit(out, FormEdit::Kind(kind));
            }
        }
    });
}

/// The row of reminder choices, each toggling one reminder time.
pub(super) fn reminder_row(f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label("Remind me");
    ui.horizontal_wrapped(|ui| {
        for (minutes, label) in REMINDER_CHOICES {
            if ui
                .selectable_label(f.reminders.contains(&minutes), label)
                .clicked()
            {
                edit(out, FormEdit::Reminder(minutes));
            }
        }
    });
}

/// The drop-down that picks the stack the entry belongs to, or none.
pub(super) fn stack_picker(
    state: &State,
    current: Option<Uid>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let stacks = state
        .vault
        .as_ref()
        .map(|v| v.overview.stacks.as_slice())
        .unwrap_or_default();
    let name = current
        .and_then(|u| stacks.iter().find(|s| s.uid == u))
        .map_or("No stack", |s| s.title.as_str());
    ComboBox::from_label("Stack")
        .selected_text(name)
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_none(), "No stack").clicked() {
                edit(out, FormEdit::Stack(None));
            }
            for s in stacks {
                if ui
                    .selectable_label(current == Some(s.uid), &s.title)
                    .clicked()
                {
                    edit(out, FormEdit::Stack(Some(s.uid)));
                }
            }
        });
}
