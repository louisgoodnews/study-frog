//! The status line of the Schedule tab: the current due date and how far off it is.
use eframe::egui;
use studyfrog_core::civil::{days_between, format_date};

use crate::theme::palette_of;
use crate::view::kit;

/// The due date and how far off it is, as a coloured pill; or a note that no due date is set.
pub(super) fn status_section(
    ui: &mut egui::Ui,
    dl: Option<&studyfrog_calendar::session::Session>,
    today: studyfrog_core::civil::Date,
) {
    match dl {
        Some(session) => {
            ui.horizontal(|ui| {
                ui.label("Current due date:");
                ui.strong(format_date(session.start.date));
            });
            let diff = days_between(today, session.start.date);
            let text = match diff {
                0 => "Due today".to_owned(),
                1 => "Due in 1 day".to_owned(),
                n if n > 1 => format!("Due in {n} days"),
                -1 => "Overdue by 1 day".to_owned(),
                n => format!("Overdue by {} days", -n),
            };
            let color = if diff < 0 {
                palette_of(ui).warning
            } else {
                palette_of(ui).accent
            };
            kit::pill(ui, &text, color);
        }
        None => {
            ui.weak("No due date set");
        }
    }
}
