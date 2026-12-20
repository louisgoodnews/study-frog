#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The achievements tab content spans the row, not a centred 780 px column (TASK-0329).

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::achievement::Metric;
use studyfrog_service::achievements::{AchievementReport, Entry};
use studyfrog_ui::model::{apply, frame};
use studyfrog_ui::msg::{Msg, MsgReports};
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// An achievement entry: unlocked on a fixed date, or open with its progress.
fn entry(rule: &str, title: &str, value: u32, threshold: u32, unlocked: bool) -> Entry {
    Entry {
        rule: rule.into(),
        title: title.into(),
        description: format!("Do {title}."),
        stack: None,
        key: String::new(),
        metric: if rule == "streak" {
            Metric::StreakDays
        } else {
            Metric::RunsFinished
        },
        value,
        threshold,
        unlocked: unlocked.then_some(studyfrog_core::time::UnixMs(1_800_000_000_000)),
    }
}

/// Two entries, one unlocked and one open, in the one group.
fn report() -> AchievementReport {
    AchievementReport {
        entries: vec![
            entry("first-run", "First run", 1, 1, true),
            entry("streak", "A week in a row", 3, 7, false),
        ],
        new: Vec::new(),
        rules_error: None,
    }
}

/// The left edge of the filter row and of the first group caption, measured in one headless frame of a window
/// `width` points wide. The filter row is the row's left edge; the group is drawn in the scroll area below it.
fn left_edges(width: f32) -> (f32, f32) {
    let (row, group, _) = edges(width);
    (row, group)
}

/// The left edge of the filter row and of the group, and the right edge of the group's progress bar, which
/// fills the card's width, measured in one headless frame of a window `width` points wide.
fn edges(width: f32) -> (f32, f32, f32) {
    let mut m = open_model();
    m.state.screen = Screen::Achievements;
    apply(
        &mut m,
        Msg::Reports(MsgReports::AchievementsChecked(Ok(report()))),
    );
    // The navbar's picture falls back to a warning sign with no glyph in the bundled fonts: draw it as tofu.
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(width, 720.0))
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    egui_extras::install_image_loaders(&h.ctx);
    h.run();
    let row = h.get_by_label("All").rect().left();
    let group = h.get_by_label("Runs (1 / 1 unlocked)").rect().left();
    let bar = h.get_by_label("3 / 7").rect().right();
    (row, group, bar)
}

/// The first group starts at the filter row's left edge at 1200 and 1600 px.
#[test]
fn achievement_groups_start_at_the_row_edge_at_wide_widths() {
    for width in [1200.0, 1600.0] {
        let (row, group) = left_edges(width);
        assert!(
            (group - row).abs() < 1.0,
            "at {width} px the group starts at {group}, not at the row's edge {row}"
        );
    }
}

/// The group's progress bar reaches within the frame margin of the right edge at 1200 and 1600 px.
#[test]
fn achievement_groups_reach_the_right_edge_at_wide_widths() {
    for width in [1200.0, 1600.0] {
        let (_, _, bar) = edges(width);
        assert!(
            bar > width - 80.0,
            "at {width} px the group's progress bar ends at {bar}, short of the row's right edge"
        );
    }
}
