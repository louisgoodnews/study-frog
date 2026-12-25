//! Input widgets of the search bar: a drop-down that picks one value, and a named single-line field.

use eframe::egui;

use crate::msg::Msg;
use crate::view::help::{tr, tr_args};

/// A drop-down of "Any" and the options; the new choice when it changed.
pub(super) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    current: Option<T>,
    options: &[(T, &str)],
) -> Option<Option<T>> {
    let any = tr("setup-state-any");
    let shown = options
        .iter()
        .find(|(v, _)| Some(*v) == current)
        .map_or(any.as_str(), |(_, name)| *name);
    let mut picked = None;
    let selected_text = tr_args(
        "library-search-choice-selected",
        &[("label", label), ("value", shown)],
    );
    let r = egui::ComboBox::from_id_salt(label)
        .selected_text(selected_text)
        .width(132.0)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(current.is_none(), any.as_str())
                .clicked()
            {
                picked = Some(None);
            }
            for (v, name) in options {
                if ui.selectable_label(current == Some(*v), *name).clicked() {
                    picked = Some(Some(*v));
                }
            }
        });
    r.response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
    picked
}

/// A single-line field of the given width with a name for screen readers; the new text when it changed.
pub(super) fn field(
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    requested: bool,
    (name, hint): (&str, &str),
    text: &str,
    width: f32,
) -> Option<String> {
    let mut edited = text.to_owned();
    let r = ui
        .add(
            egui::TextEdit::singleline(&mut edited)
                .hint_text(hint)
                .desired_width(width),
        )
        .on_hover_text(crate::view::tips::with_key(hint, "Ctrl+F or /"));
    if crate::view::search_focus::focus_field(ui.ctx(), &r, name, text.chars().count(), requested) {
        crate::view::search_focus::taken(out, name);
    }
    r.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::TextInput,
            true,
            crate::view::search_focus::named(name),
        )
    });
    (edited != text).then_some(edited)
}
