#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Homework screen's two side-by-side panels render and fill their columns above 640 px (TASK-0326).

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::civil::{Date, LocalTime};
use studyfrog_ui::model::frame;
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// A fixed clock so the Homework screen leaves its loading state.
fn clock() -> LocalTime {
    LocalTime {
        date: Date {
            year: 2026,
            month: 11,
            day: 21,
        },
        minute: 12 * 60,
    }
}

/// Renders the empty Homework screen at a desktop width and checks that both side-by-side panels are present and
/// aligned at their top edge.
#[test]
fn homework_empty_panels_sit_side_by_side_and_align_at_the_top() {
    let mut m = open_model();
    m.state.screen = Screen::Homework;
    m.state.planner.homework_now = Some(clock());
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(1200.0, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    egui_extras::install_image_loaders(&h.ctx);
    h.run();
    let left = h.get_by_label("Nothing here yet.").rect();
    let right = h.get_by_label("Timetable").rect();
    assert!(
        right.left() > left.left() + 100.0,
        "timetable should sit beside the list: left={left:?}, right={right:?}"
    );
    assert!(
        (left.top() - right.top()).abs() < 2.0,
        "both panel titles should align at the top: left={left:?}, right={right:?}"
    );
}
