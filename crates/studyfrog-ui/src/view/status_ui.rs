//! Item status on screen: the menu on the item page, the label on list rows and a stack's roll-up.

use eframe::egui::{self, ComboBox, RichText, Role, WidgetInfo};
use studyfrog_core::status::{STATUSES, Status};

use crate::theme::palette_of;
use crate::view::help::{tr, tr_args};

/// Localised name of an item status.
fn status_text(s: Status) -> String {
    tr(match s {
        Status::New => "ui-items-status-new",
        Status::Learning => "ui-items-status-learning",
        Status::Reviewing => "ui-items-status-reviewing",
        Status::Done => "ui-items-status-done",
        Status::Paused => "ui-items-status-paused",
    })
}

/// The text on the status menu: the status the item states, else "Automatic" and what the history makes of it.
pub fn menu_text(stored: Option<Status>, derived: Option<Status>) -> String {
    match (stored, derived) {
        (Some(s), _) => status_text(s),
        (None, Some(d)) => tr_args(
            "ui-items-status-automatic-derived",
            &[("status", &status_text(d))],
        ),
        (None, None) => tr("ui-items-status-automatic"),
    }
}

/// A drop-down of the statuses and "Automatic"; returns the choice when one was made
/// (`Some(None)` is "Automatic", which leaves the status to the history).
pub fn status_menu(
    ui: &mut egui::Ui,
    stored: Option<Status>,
    derived: Option<Status>,
) -> Option<Option<Status>> {
    let mut picked = None;
    let auto_lbl = tr("ui-items-status-automatic");
    let r = ComboBox::from_id_salt("item-status")
        .selected_text(menu_text(stored, derived))
        .show_ui(ui, |ui| {
            if ui.selectable_label(stored.is_none(), &auto_lbl).clicked() {
                picked = Some(None);
            }
            for s in STATUSES {
                if ui
                    .selectable_label(stored == Some(s), status_text(s))
                    .clicked()
                {
                    picked = Some(Some(s));
                }
            }
        });
    let a11y = tr("ui-items-status-menu-a11y");
    r.response
        .widget_info(move || WidgetInfo::labeled(Role::ComboBox, true, &a11y));
    picked
}

/// "3 Learning, 2 In review": the statuses that have items, in menu order.
pub fn summary_text(counts: &[(Status, u32)]) -> Option<String> {
    let parts: Vec<String> = counts
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(s, n)| {
            tr_args(
                "ui-items-status-count-part",
                &[("count", &n.to_string()), ("status", &status_text(*s))],
            )
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// A stack's roll-up line under its heading.
pub fn summary(ui: &mut egui::Ui, counts: &[(Status, u32)]) {
    if let Some(text) = summary_text(counts) {
        let weak = palette_of(ui).text_weak;
        let line = tr_args("ui-items-status-summary", &[("items", &text)]);
        ui.label(RichText::new(line).color(weak));
    }
}
