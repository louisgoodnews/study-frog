use super::*;
use crate::model::ui_language::{label, label_args};

/// Pushes a modal message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// A stack's optional due date and the reminders before it.
pub(in super::super) fn due_fields(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(&state.lang, k);
    if let Some(t) = date_field(ui, &l("ui-modals-fields-due-date"), &f.due, today_of(state)) {
        send(out, ModalMsg::Edit(Field::Due, t));
    }
    if f.due.trim().is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(l("ui-modals-fields-remind-me"));
        for (m, key) in REMINDER_CHOICES {
            let on = f.reminders.contains(&m);
            if ui.selectable_label(on, l(key)).clicked() {
                send(out, ModalMsg::ToggleReminder(m));
            }
        }
    });
}

/// Draws the picker that chooses the parent stack of a new item.
pub(in super::super) fn parent_picker(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(&state.lang, k);
    let stacks = state
        .vault
        .as_ref()
        .map(|v| stack_labels(&v.overview))
        .unwrap_or_default();
    let opt = matches!(f.kind, NewKind::Stack | NewKind::Note);
    if stacks.is_empty() && !opt {
        let warn = crate::theme::palette_of(ui).warning;
        ui.colored_label(warn, l("ui-modals-fields-no-stack"));
        return;
    }
    let none = l(["ui-modals-fields-none-top", "ui-modals-fields-none-root"]
        [(f.kind == NewKind::Note) as usize]);
    let cur = f
        .parent
        .as_deref()
        .and_then(|p| stacks.iter().find(|x| x.0 == p))
        .map_or_else(|| none.to_string(), |x| x.1.clone());
    let mut picked = f.parent.clone();
    let cb = ComboBox::from_id_salt("parent-stack")
        .selected_text(cur)
        .width(220.0);
    let r = cb.show_ui(ui, |ui| {
        if opt {
            ui.selectable_value(&mut picked, None, none.as_ref());
        }
        for (d, t) in &stacks {
            ui.selectable_value(&mut picked, Some(d.clone()), t);
        }
    });
    if picked != f.parent {
        send(out, ModalMsg::SetParent(picked));
    }
    let a11y = l([
        "ui-modals-fields-parent-stack",
        "ui-modals-fields-inside-stack",
    ][opt as usize]);
    r.response
        .widget_info(move || WidgetInfo::labeled(Role::ComboBox, true, a11y.as_ref()));
}

/// Draws the picker for the extra stacks a new item also belongs to, shown for items but not for stacks.
pub(in super::super) fn also_in_picker(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if f.kind == NewKind::Stack {
        return;
    }
    let l = |k| label(&state.lang, k);
    let stacks = state
        .vault
        .as_ref()
        .map(|v| stack_labels(&v.overview))
        .unwrap_or_default();
    let none = l("ui-modals-fields-also-none");
    let found = f
        .also_in
        .as_deref()
        .and_then(|p| stacks.iter().find(|x| x.0 == p));
    let cur = found.map_or_else(
        || none.to_string(),
        |x| label_args(&state.lang, "ui-modals-fields-also-in", &[("label", &x.1)]),
    );
    let mut picked = f.also_in.clone();
    let cb = ComboBox::from_id_salt("also-in-stack")
        .selected_text(cur)
        .width(180.0);
    let r = cb.show_ui(ui, |ui| {
        ui.selectable_value(&mut picked, None, none.as_ref());
        for (d, t) in stacks.iter().filter(|x| f.parent.as_deref() != Some(&x.0)) {
            ui.selectable_value(&mut picked, Some(d.clone()), t);
        }
    });
    if picked != f.also_in {
        send(out, ModalMsg::SetAlsoIn(picked));
    }
    let a11y = l("ui-modals-fields-also-a11y");
    r.response
        .widget_info(move || WidgetInfo::labeled(Role::ComboBox, true, a11y.as_ref()));
}

use studyfrog_core::event::Difficulty as Diff;

/// The difficulty levels offered when creating an item, from easy to difficult.
pub(in super::super) const DIFFICULTIES: [Diff; 3] = [Diff::Easy, Diff::Medium, Diff::Difficult];

/// Draws a labelled row of radio choices and returns the option the user picked, if any.
pub(in super::super) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    (current, options): (T, &[(T, &str)]),
) -> Option<T> {
    let shown = options.iter().find(|x| x.0 == current).map_or("", |x| x.1);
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
