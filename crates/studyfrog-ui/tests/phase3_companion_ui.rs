#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI tests for Phase 3 calm vector companion (`EPIC-081`) and unlock reveals (`STORY-0255`).

mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::achievement::Metric;
use studyfrog_core::time::UnixMs;
use studyfrog_service::achievements::{AchievementReport, Entry};
use studyfrog_ui::achievements::{AchievementsMsg, checked};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

fn report_with_two_unlocks() -> AchievementReport {
    let e1 = Entry {
        rule: "streak-3".into(),
        title: "Three-day streak".into(),
        description: "Study 3 days in a row".into(),
        stack: None,
        key: String::new(),
        metric: Metric::StreakDays,
        value: 3,
        threshold: 3,
        unlocked: Some(UnixMs(1_000)),
    };
    let e2 = Entry {
        rule: "runs-5".into(),
        title: "Five runs".into(),
        description: "Finish 5 runs".into(),
        stack: None,
        key: String::new(),
        metric: Metric::RunsFinished,
        value: 5,
        threshold: 5,
        unlocked: Some(UnixMs(2_000)),
    };
    AchievementReport {
        entries: vec![e1.clone(), e2.clone()],
        new: vec![e1, e2],
        rules_error: None,
    }
}

#[test]
fn unlock_reveal_queues_equips_and_dismisses_cleanly() {
    let mut m = open_model();
    m.state.screen = Screen::Achievements;
    m.state.app.appearance.reduced_motion = true;
    let mut s = m.state;
    let _ = checked(&mut s, Ok(report_with_two_unlocks()));
    s.notice = None;
    m.state = s;

    let mut h = harness(m);
    h.run_steps(4);

    assert!(
        h.query_by_label("Achievement unlocked: Three-day streak")
            .is_some()
    );
    assert!(
        h.query_by_label_contains("Unlocked companion reward: Sage Pond")
            .is_some()
    );

    h.get_by_label("Equip").click();
    h.run_steps(2);
    assert_eq!(
        h.state().0.state.app.companion_skin.as_deref(),
        Some("sage-pond")
    );

    h.get_by_label("Dismiss").click();
    h.run_steps(3);
    assert!(
        h.query_by_label("Achievement unlocked: Five runs")
            .is_some()
    );

    h.get_by_label("Dismiss").click();
    h.run_steps(3);
    assert!(h.state().0.state.unlock_queue.active.is_none());
}

#[test]
fn companion_wardrobe_renders_and_can_be_toggled_off() {
    let mut m = open_model();
    m.state.screen = Screen::Achievements;
    m.state.achievements = Some(report_with_two_unlocks());
    let mut h = harness(m);
    h.run_steps(4);

    assert!(h.query_by_label_contains("StudyFrog Companion").is_some());
    assert!(h.query_by_label("Show companion frog").is_some());

    let (s, _) = studyfrog_ui::update::update(
        h.state().0.state.clone(),
        Msg::Achievements(AchievementsMsg::ToggleCompanion(false)),
    );
    assert!(s.app.companion_off);
}
