//! The workload-versus-retention curve with its recommendation and the button that applies it, for the vault
//! (Reports > Workload) and for a stack (its Reports tab) (STORY-0106). Every number is text.

use eframe::egui;
use studyfrog_report::cmrr::{CmrrPoint, CmrrReport};

use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::view::report_rows::{DetailRow, detail_rows};
use crate::view::reports::i18n::{ui_text, ui_text_args};

/// Returns the labels of the report point that match the recommended, least-work and current retention, as a parenthesised suffix.
fn marks(x: &CmrrPoint, r: &CmrrReport, current: f32) -> String {
    let near = |a: f32, b: f32| (a - b).abs() < 0.005;
    let mut m: Vec<String> = Vec::new();
    if r.recommended.is_some_and(|v| near(v, x.retention)) {
        m.push(ui_text("reports-cmrr-recommended"));
    }
    if r.min_workload_retention
        .is_some_and(|v| near(v, x.retention))
    {
        m.push(ui_text("reports-cmrr-least-work"));
    }
    if near(current, x.retention) {
        m.push(ui_text("reports-cmrr-now"));
    }
    if m.is_empty() {
        String::new()
    } else {
        format!(" ({})", m.join(", "))
    }
}

/// Builds the detail rows of the retention report, one per point, with its label, bar fraction, daily time and details.
fn rows(r: &CmrrReport, current: f32) -> Vec<DetailRow> {
    let most = r
        .points
        .iter()
        .map(|x| x.daily_minutes)
        .fold(0.0_f32, f32::max);
    r.points
        .iter()
        .map(|x| {
            let minutes = format!("{:.1}", x.daily_minutes);
            let reviews = format!("{:.0}", x.daily_reviews);
            let memorized = format!("{:.0}", x.memorized);
            let percent = format!("{:.0}", x.mean_retention * 100.0);
            let efficiency = format!("{:.1}", x.efficiency);
            DetailRow {
                label: format!("{:.2}{}", x.retention, marks(x, r, current)),
                fraction: if most > 0.0 {
                    x.daily_minutes / most
                } else {
                    0.0
                },
                value: ui_text_args("reports-cmrr-min-day", &[("minutes", &minutes)]),
                detail: ui_text_args(
                    "reports-cmrr-detail",
                    &[
                        ("reviews", &reviews),
                        ("memorized", &memorized),
                        ("percent", &percent),
                        ("efficiency", &efficiency),
                    ],
                ),
            }
        })
        .collect()
}

/// The curve of `report` for the vault (`folder` `None`) or a stack, named `name`, whose retention is `current`.
pub fn draw(
    report: &CmrrReport,
    current: f32,
    folder: Option<&str>,
    name: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let days = report.days.to_string();
    ui.weak(ui_text_args("reports-cmrr-intro", &[("days", &days)]));
    let Some(best) = report.recommended else {
        ui.label(ui_text("reports-cmrr-empty"));
        return;
    };
    let least = report.min_workload_retention.unwrap_or(best);
    let lowest = studyfrog_report::cmrr::RETENTION_GRID[0];
    let floor = if least > lowest + 0.005 {
        let least_s = format!("{least:.2}");
        ui_text_args("reports-cmrr-floor-above", &[("least", &least_s)])
    } else {
        let lowest_s = format!("{lowest:.2}");
        ui_text_args("reports-cmrr-floor-lowest", &[("lowest", &lowest_s)])
    };
    let best_s = format!("{best:.2}");
    let current_s = format!("{current:.2}");
    ui.label(ui_text_args(
        "reports-cmrr-recommended-line",
        &[
            ("name", name),
            ("best", &best_s),
            ("current", &current_s),
            ("floor", &floor),
        ],
    ));
    detail_rows(
        ui,
        &format!("cmrr-{}", folder.unwrap_or("vault")),
        &rows(report, current),
    );
    let button_label = ui_text_args("reports-cmrr-apply", &[("best", &best_s), ("name", name)]);
    if ui
        .add_enabled(
            (best - current).abs() >= 0.005,
            egui::Button::new(button_label),
        )
        .on_hover_text(ui_text("reports-cmrr-apply-hint"))
        .clicked()
    {
        let permille = (best * 1000.0).round() as u16;
        out.push(Msg::Explorer(ExplorerMsg::ApplyRetention(
            folder.map(str::to_owned),
            permille,
        )));
    }
}
