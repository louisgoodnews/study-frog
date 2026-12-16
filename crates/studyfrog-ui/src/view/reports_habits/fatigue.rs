//! The Within a run section of the Habits tab: where recall starts to fall, and the pace by time and by position.

use super::*;

/// The rows of one pace table, one for each bucket that has reviews.
fn pace_rows(buckets: &[PaceBucket], unit: &str) -> Vec<DetailRow> {
    buckets
        .iter()
        .filter(|b| b.reviews > 0)
        .map(|b| {
            let r = pace_rate(b).unwrap_or(0.0);
            DetailRow {
                label: range(b, unit),
                fraction: r,
                value: percent(r),
                detail: format!("of {}, {}", b.reviews, seconds(b.median_ms)),
            }
        })
        .collect()
}

/// The Within a run section: where accuracy starts to fall, and the recall and pace by time and by position.
pub(super) fn fatigue(f: &FatigueReport, ui: &mut egui::Ui) {
    kit::section(ui, "Within a run");
    ui.weak("Recall and time to reveal by how long the run had been going (pauses left out) and by the item's place in it.");
    match &f.inflection {
        Some(i) => {
            let items = i
                .items
                .map_or(String::new(), |n| format!(" (about {n} items)"));
            ui.label(format!(
                "Your accuracy holds for about {} minutes{items}; after that the median time to answer rises {:.0} % and recall drops {:.0} points. Runs of about {} minutes suit you.",
                i.minutes,
                i.latency_rise.max(0.0) * 100.0,
                i.recall_drop_points.max(0.0),
                i.minutes
            ));
        }
        None if f.sessions > 0 => {
            ui.label(format!(
                "No point of fatigue found in {} run(s): recall and pace hold steady.",
                f.sessions
            ));
        }
        None => {
            ui.label("No runs recorded yet.");
        }
    }
    ui.label(format!("First ten minutes: {}", pace_text(&f.baseline)));
    detail_rows(ui, "reports-fatigue-time", &pace_rows(&f.by_time, "min"));
    ui.add_space(8.0);
    detail_rows(
        ui,
        "reports-fatigue-position",
        &pace_rows(&f.by_position, "items"),
    );
}
