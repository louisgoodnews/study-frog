//! Shared helpers of the appearance settings: the message sender, the caption and card group, and the choice row.

use super::*;

/// Queues one appearance message.
pub(super) fn send(out: &mut Vec<Msg>, m: AppearanceMsg) {
    out.push(Msg::Appearance(m));
}

/// A caption and, under it, a card across the row that holds the group's controls (TASK-0331).
pub(super) fn group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    kit::caption(ui, title);
    home_hero::card_spanning(ui, |ui| home_hero::measured(ui, add));
}

/// A row of choices, one selected; the new choice when one was picked. Each is named "`name`: `label`" for screen readers.
pub(crate) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    name: &str,
    current: T,
    options: &[(T, &str)],
) -> Option<T> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for (value, label) in options {
            let r = ui.selectable_label(current == *value, *label);
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{name}: {label}")));
            if r.clicked() {
                picked = Some(*value);
            }
        }
    });
    picked
}
