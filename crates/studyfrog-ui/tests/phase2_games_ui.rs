#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless UI tests for Phase 2 serious-game and Initial Learning modes (`EPIC-079`, `EPIC-080`).

mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::blitz_gate::BlitzEligibility;
use studyfrog_rehearsal::encode_gate::{EncodeItem, ScaffoldKind};
use studyfrog_rehearsal::quiz_grid::{CellStatus, QuizCell};
use studyfrog_rehearsal::sequence::SequenceStep;
use studyfrog_rehearsal::survival::SurvivalItem;
use studyfrog_ui::effect::{Effect, EffectBrowse};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::SetupStep;
use studyfrog_ui::setup::games::{Phase2Kind, Phase2Loaded, Phase2Msg};
use studyfrog_ui::state::Screen;
use studyfrog_ui::update::update;

#[test]
fn setup_how_exposes_phase2_modes_and_blitz_check() {
    let mut m = open_model();
    m.state.screen = Screen::Rehearse;
    m.state.rehearse.step = SetupStep::How;
    let mut h = harness(m);
    h.run_steps(4);

    for label in [
        "Initial Learning (Encode)",
        "Survival (3 Hearts)",
        "Sequence Order",
        "Quiz Grid",
        "Check Blitz readiness",
    ] {
        assert!(h.query_by_label(label).is_some(), "missing {label}");
    }

    h.get_by_label("Survival (3 Hearts)").click();
    h.run_steps(2);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Browse(EffectBrowse::LoadPhase2(Phase2Kind::Survival, _))
    )));

    let (s, _) = update(
        h.state().0.state.clone(),
        Msg::Phase2(Phase2Msg::BlitzChecked(Ok(BlitzEligibility::Refused {
            reason: "Blitz requires learned items".into(),
        }))),
    );
    assert!(s.notice.unwrap().text.contains("Blitz requires"));
}

#[test]
fn encode_gate_and_survival_debrief_trigger_drill_without_fsrs_pollution() {
    let m = open_model();
    let (s, _) = update(
        m.state,
        Msg::Phase2(Phase2Msg::Loaded(Phase2Loaded::Encode(Ok(vec![
            EncodeItem {
                uid: Uid(100),
                title: "ATP".into(),
                prompt: "What is ATP?".into(),
                answer: "Cellular energy currency".into(),
                hint: "Worked cue: Cellular energy".into(),
                scaffold: ScaffoldKind::WorkedCue,
                is_new: true,
            },
        ])))),
    );
    let mut m = open_model();
    m.state = s;
    m.state.screen = Screen::Rehearse;
    let mut h = harness(m);
    h.run_steps(3);
    h.get_by_label("Test recall at gate").click();
    h.run_steps(3);
    h.get_by_label("Reveal answer").click();
    h.run_steps(3);
    h.get_by_label("Missed").click();
    h.run_steps(3);
    assert!(h.query_by_label("Drill missed items (1)").is_some());

    let (s2, fx) = update(
        h.state().0.state.clone(),
        Msg::Phase2(Phase2Msg::Loaded(Phase2Loaded::Survival(Ok(vec![
            SurvivalItem {
                uid: Uid(101),
                title: "Osmosis".into(),
                prompt: "Define osmosis".into(),
                answer: "Water diffusion".into(),
                is_due_or_weak: true,
            },
        ])))),
    );
    assert!(fx.is_empty());
    let (s3, _) = update(s2, Msg::Phase2(Phase2Msg::SurvivalReveal));
    let (s4, _) = update(s3, Msg::Phase2(Phase2Msg::SurvivalRate(false)));
    assert!(s4.rehearse.phase2.is_some());

    let (s5, _) = update(
        s4,
        Msg::Phase2(Phase2Msg::Loaded(Phase2Loaded::Sequence(Ok(vec![
            SequenceStep {
                uid: Uid(102),
                label: "A".into(),
                target_pos: 1,
                is_due_or_weak: true,
            },
            SequenceStep {
                uid: Uid(103),
                label: "B".into(),
                target_pos: 0,
                is_due_or_weak: true,
            },
        ])))),
    );
    let (s6, _) = update(s5, Msg::Phase2(Phase2Msg::SequenceSwap(0, 1)));
    let (s7, _) = update(s6, Msg::Phase2(Phase2Msg::SequenceSubmit));
    assert!(s7.rehearse.phase2.is_some());

    let (s8, _) = update(
        s7,
        Msg::Phase2(Phase2Msg::Loaded(Phase2Loaded::QuizGrid(Ok(vec![
            QuizCell {
                uid: Uid(104),
                category: "Bio".into(),
                tier: 100,
                prompt: "Q".into(),
                answer: "A".into(),
                is_due_or_weak: true,
                status: CellStatus::Open,
            },
        ])))),
    );
    let (s9, _) = update(s8, Msg::Phase2(Phase2Msg::QuizPick(0)));
    let (s10, _) = update(s9, Msg::Phase2(Phase2Msg::QuizReveal));
    let (s11, _) = update(s10, Msg::Phase2(Phase2Msg::QuizAnswer(false)));
    assert!(s11.rehearse.phase2.is_some());
}
