//! The performance explorer: where the user is in the vault, how it went, and what is one level down.
mod rest;
use rest::*;

use crate::msg::MsgBrowse;

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::plan::item_kind_name;
use studyfrog_md::rfc3339::format_rfc3339;
use studyfrog_report::explore::{Perf, success_percent};
use studyfrog_service::explore::{Explorer, Period, Row, RowKind, Scope};

use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{explorer_charts, home_hero, kit};

/// The time periods the explorer offers, with their labels.
const PERIODS: [(Period, &str); 3] = [
    (Period::All, "All time"),
    (Period::Days(30), "Last 30 days"),
    (Period::Days(7), "Last 7 days"),
];

/// Pushes an explorer message onto the output.
fn send(out: &mut Vec<Msg>, m: ExplorerMsg) {
    out.push(Msg::Explorer(m));
}

/// Formats a duration in milliseconds as seconds with one decimal place.
pub(super) fn seconds(ms: u32) -> String {
    format!("{:.1} s", f64::from(ms) / 1000.0)
}

/// Formats a duration in milliseconds as seconds below 90 seconds, and as whole minutes above that.
pub(super) fn minutes(ms: u64) -> String {
    match ms / 1000 {
        s if s < 90 => format!("{s} s"),
        s => format!("{} min", s / 60),
    }
}

/// Formats an optional timestamp as its calendar date, or a dash when it is absent.
pub(super) fn day_of(ms: Option<i64>) -> String {
    ms.and_then(|t| format_rfc3339(studyfrog_core::time::UnixMs(t)))
        .map_or("-".to_owned(), |t| t[..10].to_owned())
}

/// Formats the share of good or easy answers as a percentage, or a dash when it is unknown.
pub(super) fn percent(p: &Perf) -> String {
    success_percent(p).map_or("-".to_owned(), |v| format!("{v} %"))
}

/// The screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(e) = &state.explorer.data else {
        ui.label("Looking at your history…");
        return;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            crumbs(e, ui, out);
            periods(state, ui, out);
            ui.add_space(6.0);
            if e.perf.reviews == 0 {
                ui.label("No reviews here yet for this period.");
            }
            explorer_charts::tiles(&e.perf, ui);
            ui.add_space(8.0);
            ui.columns(2, |c| {
                explorer_charts::ratings(&e.perf, &mut c[0]);
                explorer_charts::chart(&e.chart, &mut c[1]);
            });
            item_history(e, ui, out);
            subjects(e, ui);
            rows(e, ui, out);
        });
}

/// Draws the breadcrumb trail of the explorer, with a link to every part except the last.
fn crumbs(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        let last = e.crumbs.len().saturating_sub(1);
        for (i, (label, scope)) in e.crumbs.iter().enumerate() {
            if i == last {
                ui.label(
                    RichText::new(label)
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .strong(),
                );
            } else {
                if ui
                    .link(label)
                    .on_hover_text("Goes back to this stack or folder.")
                    .clicked()
                {
                    send(out, ExplorerMsg::Open(scope.clone()));
                }
                ui.label("›");
            }
        }
    });
}
