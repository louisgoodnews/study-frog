//! The small badges of an assignment row: solo or group, and the status of the work.

use eframe::egui::{self, RichText};
use studyfrog_core::classroom::{Assignment, AssignmentKind};
use studyfrog_core::classroom_status::WorkStatus;

use crate::theme::{palette_of, tint};

/// "Solo" or "Group", whose accessible name says which kind of task it marks.
pub(super) fn kind_badge(ui: &mut egui::Ui, task: &Assignment) {
    let (text, access) = match task.kind {
        AssignmentKind::Solo { .. } => ("Solo", "Solo task"),
        AssignmentKind::Group { .. } => ("Group", "Group task"),
    };
    tag(
        ui,
        text,
        access,
        tint(palette_of(ui).alt, 40),
        palette_of(ui).alt,
    );
}

/// The status badge: `assigned`, `submitted` or `graded`, named "Status: ..." for assistive tech.
pub fn status_badge(ui: &mut egui::Ui, status: WorkStatus) {
    let pal = palette_of(ui);
    let (text, color) = match status {
        WorkStatus::Assigned => ("assigned", pal.text_weak),
        WorkStatus::Submitted => ("submitted", pal.alt),
        WorkStatus::Graded => ("graded", pal.success),
    };
    tag(ui, text, &format!("Status: {text}"), tint(color, 40), color);
}

/// A small tinted tag whose visible text is also its accessible name.
fn tag(ui: &mut egui::Ui, text: &str, access: &str, fill: egui::Color32, color: egui::Color32) {
    let tag = egui::Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().strong().color(color))
        })
        .inner;
    tag.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, access));
}
