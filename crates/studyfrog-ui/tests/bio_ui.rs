#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI tests for `EPIC-078` (Bio recording & Reports > Bio) and `STORY-0253` (mid/post-run prompts).

mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::bio::{BioEvent, BioKind, BioPromptTiming};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::bio::{BioCorrelation, BioSummary};
use studyfrog_service::bio::BioSnapshot;
use studyfrog_ui::effect::{Effect, EffectBrowse};
use studyfrog_ui::explorer_ui::ReportTab;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::bio::{BioMsg, BioSnapshotRef};
use studyfrog_ui::state::Screen;
use studyfrog_ui::update::update;

#[test]
fn reports_bio_tab_renders_summary_quick_log_and_timeline() {
    let mut m = open_model();
    m.state.screen = Screen::Reports;
    m.state.explorer.tab = ReportTab::Bio;
    let snap = BioSnapshot {
        events: vec![BioEvent {
            uid: Uid(55),
            kind: BioKind::Drink,
            at_ms: UnixMs(1_000),
            end_ms: None,
            label: Some("Water".into()),
            amount: Some("500 ml".into()),
            note: None,
        }],
        summary: BioSummary {
            eat_count_24h: 2,
            drink_count_24h: 4,
            sleep_minutes_24h: 450,
            total_events: 1,
            ..BioSummary::default()
        },
        correlation: BioCorrelation::default(),
    };
    let (s, _) = update(m.state, Msg::Bio(BioMsg::Loaded(Ok(BioSnapshotRef(snap)))));
    m.state = s;

    let mut h = harness(m);
    h.run_steps(4);

    assert!(h.query_by_label("Ate (just now)").is_some());
    assert!(h.query_by_label("Drank (just now)").is_some());
    assert!(h.query_by_label("Slept 7h (last night)").is_some());
    assert!(h.query_by_label_contains("Meals: 2").is_some());

    h.get_by_label("Drank (just now)").click();
    h.run_steps(2);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Browse(EffectBrowse::LogBio {
            kind: BioKind::Drink,
            ago_minutes: 0,
            ..
        })
    )));
}

#[test]
fn bio_prompt_timing_and_skip_work_cleanly() {
    let m = open_model();
    let (s, _) = update(
        m.state,
        Msg::Bio(BioMsg::SetTiming(BioPromptTiming::MidRun)),
    );
    assert_eq!(s.bio.timing, BioPromptTiming::MidRun);
    let (s2, _) = update(s, Msg::Bio(BioMsg::DismissPrompt));
    assert!(s2.bio.dismissed);
}
