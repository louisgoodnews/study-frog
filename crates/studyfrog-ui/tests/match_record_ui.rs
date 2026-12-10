#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A finished match round is handed to the worker once, as a run to store (STORY-0259).

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::match_mode::TileKind;
use studyfrog_service::match_entries::MatchPairEntry;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::match_ui::{MatchEffect, MatchMsg, MatchUiState, new_match_ui};
use studyfrog_ui::state::{Screen, State};

/// Applies a match message to the state, as the app does, and returns the state with its effects.
fn update(mut state: State, msg: MatchMsg) -> (State, Vec<studyfrog_ui::effect::Effect>) {
    let fx = studyfrog_ui::match_ui::update(&mut state, msg);
    (state, fx)
}

fn entry(n: u128) -> MatchPairEntry {
    MatchPairEntry {
        uid: Uid(n),
        prompt: format!("P{n}"),
        answer: format!("A{n}"),
        is_due: false,
        familiarity: None,
    }
}

fn round_of_three() -> MatchUiState {
    let pairs: Vec<(String, String)> = (1..=3)
        .map(|n| (format!("P{n}"), format!("A{n}")))
        .collect();
    let mut ms = new_match_ui(pairs, 0, 7);
    ms.round_entries = (1..=3).map(entry).collect();
    ms
}

fn tile(ms: &MatchUiState, pair: usize, kind: TileKind) -> usize {
    ms.session
        .tiles
        .iter()
        .position(|t| t.pair_id == pair && t.kind == kind)
        .unwrap()
}

#[test]
fn a_completed_round_is_recorded_once_with_each_pair_and_its_first_try() {
    let ms = round_of_three();
    let mut state = State {
        screen: Screen::Match,
        now: 1.0,
        wall_ms: 1_700_000_000_000,
        match_state: Some(Box::new(ms)),
        ..Default::default()
    };
    // Pair 0 cleanly, a wrong tap between pairs 1 and 2, then pairs 1 and 2 properly.
    let taps = [
        (0, TileKind::Prompt),
        (0, TileKind::Answer),
        (1, TileKind::Prompt),
        (2, TileKind::Answer),
        (1, TileKind::Prompt),
        (1, TileKind::Answer),
        (2, TileKind::Prompt),
        (2, TileKind::Answer),
    ];
    let mut recorded = Vec::new();
    for (pair, kind) in taps {
        let idx = tile(state.match_state.as_deref().unwrap(), pair, kind);
        let (next, fx) = update(state, MatchMsg::SelectTile(idx));
        state = next;
        recorded.extend(
            fx.into_iter()
                .filter(|e| matches!(e, Effect::Match(MatchEffect::RecordRound { .. }))),
        );
    }
    assert_eq!(recorded.len(), 1, "the round is recorded once");
    let Effect::Match(MatchEffect::RecordRound { round, .. }) = &recorded[0] else {
        panic!("expected a record effect");
    };
    let items: Vec<Uid> = round.pairs.iter().map(|p| p.item).collect();
    assert_eq!(items, [Uid(1), Uid(2), Uid(3)]);
    assert!(round.pairs[0].first_try, "pair 1 had no wrong tap");
    assert!(!round.pairs[1].first_try, "pair 2 had a wrong tap");

    let idx = tile(state.match_state.as_deref().unwrap(), 0, TileKind::Prompt);
    let (_, fx) = update(state, MatchMsg::SelectTile(idx));
    assert!(
        fx.iter()
            .all(|e| !matches!(e, Effect::Match(MatchEffect::RecordRound { .. }))),
        "a tap after the round is over records nothing"
    );
}
