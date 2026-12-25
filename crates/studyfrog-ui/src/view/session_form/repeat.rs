//! The repeat rows of the session form: the repeat choice, its interval, weekdays and end.

use super::*;
use crate::view::help::tr;

/// Catalogue keys of the short weekday names, Monday first, for the weekly repeat checkboxes.
const DAY_KEYS: [&str; 7] = [
    "calendar-weekday-short-mon",
    "calendar-weekday-short-tue",
    "calendar-weekday-short-wed",
    "calendar-weekday-short-thu",
    "calendar-weekday-short-fri",
    "calendar-weekday-short-sat",
    "calendar-weekday-short-sun",
];

/// The repeat choices and, when repeating, the interval, the weekdays of a weekly repeat and the end.
pub(super) fn repeat_rows(f: &SessionForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        for (kind, key) in [
            (RepeatKind::Never, "calendar-repeat-never"),
            (RepeatKind::Daily, "calendar-repeat-daily"),
            (RepeatKind::Weekly, "calendar-repeat-weekly"),
            (RepeatKind::Monthly, "calendar-repeat-monthly"),
        ] {
            if ui.selectable_label(f.repeat == kind, tr(key)).clicked() {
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
        &tr("calendar-repeat-every"),
        &f.every,
        FormEdit::Every,
    );
    if f.repeat == RepeatKind::Weekly {
        ui.horizontal_wrapped(|ui| {
            for (i, key) in DAY_KEYS.iter().enumerate() {
                let mut on = f.days & (1 << i) != 0;
                if ui.checkbox(&mut on, tr(key)).changed() {
                    edit(out, FormEdit::Day(i as u8, on));
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        for (kind, key) in [
            (EndsKind::Forever, "calendar-repeat-ends-forever"),
            (EndsKind::On, "calendar-repeat-ends-on"),
            (EndsKind::After, "calendar-repeat-ends-after"),
        ] {
            if ui.selectable_label(f.ends == kind, tr(key)).clicked() {
                edit(out, FormEdit::Ends(kind));
            }
        }
    });
    if f.ends != EndsKind::Forever {
        field(
            ui,
            out,
            &tr("calendar-repeat-ends-value"),
            &f.ends_value,
            FormEdit::EndsValue,
        );
    }
}
