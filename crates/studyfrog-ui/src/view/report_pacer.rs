//! The exam pacer of a stack as a card: the daily quota of new cards and reviews to be ready on the exam day
//! (STORY-0105). Shown on the Workload tab of the reports and on the stack's Summary and Reports tabs.

use eframe::egui;
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_service::analytics_plan::StackPace;

use crate::view::help::{tr_args, tr_count_args};

/// Converts a signed day count into a non-negative `usize` for plural selection.
fn day_count(days: i64) -> usize {
    usize::try_from(days).unwrap_or(0)
}

/// The lines of one pacer, as plain sentences.
pub fn lines(s: &StackPace) -> Vec<String> {
    let p = &s.pace;
    let pct = format!("{:.0}", p.ready_share * 100.0);
    let verdict = tr_args(
        if p.on_track {
            "reports-pacer-on-track"
        } else {
            "reports-pacer-behind"
        },
        &[("pct", &pct)],
    );
    let date = format_date(date_from_days(s.exam_day));
    let exam_line = tr_count_args(
        "reports-pacer-exam-line",
        "n",
        day_count(p.days_left),
        &[("title", &s.title), ("date", &date)],
    );
    let new_cards = tr_count_args(
        "reports-pacer-new-cards",
        "n",
        usize::try_from(p.required_new_per_day).unwrap_or(0),
        &[],
    );
    let study_days = tr_count_args("reports-pacer-days", "n", day_count(p.study_days), &[]);
    let rest_days = tr_count_args(
        "reports-pacer-days",
        "n",
        day_count(p.days_left - p.study_days),
        &[],
    );
    let unseen = p.unseen_items.to_string();
    let study_line = tr_args(
        "reports-pacer-study-line",
        &[
            ("new_cards", &new_cards),
            ("study_days", &study_days),
            ("unseen", &unseen),
            ("rest_days", &rest_days),
        ],
    );
    let reviews = tr_count_args(
        "reports-pacer-reviews",
        "n",
        p.reviews_per_day.round().max(0.0) as usize,
        &[],
    );
    let min_fmt = format!("{:.1}", p.minutes_per_day);
    let min_n = if min_fmt == "1.0" {
        1
    } else {
        let r = p.minutes_per_day.round().max(0.0) as usize;
        if r == 1 { 2 } else { r }
    };
    let minutes = tr_count_args(
        "reports-pacer-minutes",
        "n",
        min_n,
        &[("formatted", &min_fmt)],
    );
    let volatile_cards = tr_count_args("reports-pacer-cards", "n", p.volatile_items, &[]);
    let consolidation_reviews = tr_count_args(
        "reports-pacer-consolidation-reviews",
        "n",
        p.consolidation_reviews.round().max(0.0) as usize,
        &[],
    );
    let workload_line = tr_args(
        "reports-pacer-workload-line",
        &[
            ("reviews", &reviews),
            ("minutes", &minutes),
            ("volatile_cards", &volatile_cards),
            ("consolidation_reviews", &consolidation_reviews),
        ],
    );
    vec![exam_line, study_line, workload_line, verdict]
}

/// The card.
pub fn draw(s: &StackPace, ui: &mut egui::Ui) {
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for (i, line) in lines(s).iter().enumerate() {
            if i == 0 {
                ui.strong(line);
            } else {
                ui.label(line);
            }
        }
    });
}

/// The pacer of the stack at `folder`, if it has an exam ahead.
pub fn of_stack<'a>(state: &'a crate::state::State, folder: &str) -> Option<&'a StackPace> {
    state
        .reports
        .as_ref()?
        .analytics
        .plan
        .pacers
        .iter()
        .find(|p| p.folder == folder)
}
