//! The status line of the Schedule tab: the current due date and how far off it is.
use eframe::egui;
use studyfrog_core::civil::{days_between, format_date};

use crate::theme::palette_of;
use crate::view::image::placeholder;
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
                ui.label(placeholder("ui-items-schedule-current-due", &[]));
                ui.strong(format_date(session.start.date));
            });
            let diff = days_between(today, session.start.date);
            let text = match diff {
                0 => placeholder("ui-items-schedule-due-today", &[]),
                1 => placeholder("ui-items-schedule-due-one", &[]),
                2.. => placeholder("ui-items-schedule-due-days", &[("days", &diff.to_string())]),
                -1 => placeholder("ui-items-schedule-overdue-one", &[]),
                _ => placeholder(
                    "ui-items-schedule-overdue-days",
                    &[("days", &(-diff).to_string())],
                ),
            };
            let color = if diff < 0 {
                palette_of(ui).warning
            } else {
                palette_of(ui).accent
            };
            kit::pill(ui, &text, color);
        }
        None => {
            ui.weak(placeholder("ui-items-schedule-none", &[]));
        }
    }
}
