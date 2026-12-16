//! A choice chip for the Properties tab: a selectable label that names its group for assistive technology.
use eframe::egui::{self, Role, WidgetInfo};

/// A choice among several, named "Priority: low" for assistive technology.
pub(super) fn chip(ui: &mut egui::Ui, selected: bool, (group, word): (&str, &str)) -> bool {
    let r = ui.selectable_label(selected, word);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{group}: {word}")));
    r.clicked()
}
