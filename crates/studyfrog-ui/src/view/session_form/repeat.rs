//! The repeat rows of the session form: the repeat choice, its interval, weekdays and end.

use super::*;

/// The short names of the weekdays, Monday first, for the weekly repeat checkboxes.
const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// The repeat choices and, when repeating, the interval, the weekdays of a weekly repeat and the end.
pub(super) fn repeat_rows(f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        for (kind, label) in [
            (RepeatKind::Never, "Does not repeat"),
            (RepeatKind::Daily, "Daily"),
            (RepeatKind::Weekly, "Weekly"),
            (RepeatKind::Monthly, "Monthly"),
        ] {
            if ui.selectable_label(f.repeat == kind, label).clicked() {
                edit(out, FormEdit::Repeat(kind));
            }
        }
    });
    if f.repeat == RepeatKind::Never {
        return;
    }
    field(
        ui,
        out,
        "Repeat every (interval)",
        &f.every,
        FormEdit::Every,
    );
    if f.repeat == RepeatKind::Weekly {
        ui.horizontal_wrapped(|ui| {
            for (i, name) in DAY_NAMES.iter().enumerate() {
                let mut on = f.days & (1 << i) != 0;
                if ui.checkbox(&mut on, *name).changed() {
                    edit(out, FormEdit::Day(i as u8, on));
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        for (kind, label) in [
            (EndsKind::Forever, "Never ends"),
            (EndsKind::On, "Ends on a date"),
            (EndsKind::After, "Ends after a count"),
        ] {
            if ui.selectable_label(f.ends == kind, label).clicked() {
                edit(out, FormEdit::Ends(kind));
            }
        }
    });
    if f.ends != EndsKind::Forever {
        field(
            ui,
            out,
            "End date or count",
            &f.ends_value,
            FormEdit::EndsValue,
        );
    }
}
