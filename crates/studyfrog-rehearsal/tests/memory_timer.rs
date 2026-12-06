#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for Memory Mode time limits and completion: clock ticks, timeouts and finished sessions.

use studyfrog_rehearsal::memory::{
    FlipError, MemoryOutcome, flip_tile, new_memory_session, tick_memory_timer,
};
use studyfrog_rehearsal::memory_deck::{FlipState, TileRole};

fn cards(n: usize) -> Vec<(String, String)> {
    (0..n).map(|i| (format!("q{i}"), format!("a{i}"))).collect()
}

fn index_of(
    tiles: &[studyfrog_rehearsal::memory_deck::MemoryTile],
    pair: u32,
    role: TileRole,
) -> usize {
    tiles
        .iter()
        .find(|t| t.pair == pair && t.role == role)
        .unwrap()
        .index
}

#[test]
fn clearing_every_pair_completes_the_session_with_its_time() {
    let mut s = new_memory_session(&cards(2), 2, 9, 1000, None);
    s = tick_memory_timer(&s, 4200);
    for pair in 0..2u32 {
        let f = index_of(&s.tiles, pair, TileRole::Front);
        let b = index_of(&s.tiles, pair, TileRole::Back);
        s = flip_tile(&s, f).unwrap();
        s = flip_tile(&s, b).unwrap();
    }
    assert_eq!(s.best_streak, 2);
    assert_eq!(
        s.outcome,
        Some(MemoryOutcome::Completed { elapsed_ms: 4200 })
    );
    assert_eq!(flip_tile(&s, 0), Err(FlipError::Finished));
}

#[test]
fn the_time_limit_ends_the_session_and_time_never_runs_backwards() {
    let s = new_memory_session(&cards(3), 3, 1, 1000, Some(60_000));
    let s = tick_memory_timer(&s, 59_999);
    assert!(s.outcome.is_none());
    let s = tick_memory_timer(&s, 60_000);
    assert_eq!(s.outcome, Some(MemoryOutcome::TimedOut));
    let back = tick_memory_timer(&s, 10);
    assert_eq!(back.elapsed_ms, 60_000);
}

#[test]
fn a_finished_game_keeps_its_time_on_later_ticks() {
    let mut s = new_memory_session(&cards(2), 2, 9, 1000, None);
    s = tick_memory_timer(&s, 30_000);
    for pair in 0..2u32 {
        let f = index_of(&s.tiles, pair, TileRole::Front);
        let b = index_of(&s.tiles, pair, TileRole::Back);
        s = flip_tile(&s, f).unwrap();
        s = flip_tile(&s, b).unwrap();
    }
    let later = tick_memory_timer(&s, 90_000);
    assert_eq!(later.elapsed_ms, 30_000);
    assert_eq!(
        later.outcome,
        Some(MemoryOutcome::Completed { elapsed_ms: 30_000 })
    );
}

#[test]
fn a_timeout_turns_the_unmatched_cards_face_up() {
    let mut s = new_memory_session(&cards(4), 4, 3, 1000, Some(60_000));
    let f = index_of(&s.tiles, 0, TileRole::Front);
    let b = index_of(&s.tiles, 0, TileRole::Back);
    s = flip_tile(&s, f).unwrap();
    s = flip_tile(&s, b).unwrap();
    let open = s
        .tiles
        .iter()
        .position(|t| t.state == FlipState::FaceDown)
        .unwrap();
    s = flip_tile(&s, open).unwrap();
    let s = tick_memory_timer(&s, 60_000);
    assert_eq!(s.outcome, Some(MemoryOutcome::TimedOut));
    let matched = s
        .tiles
        .iter()
        .filter(|t| t.state == FlipState::Matched)
        .count();
    let face_up = s
        .tiles
        .iter()
        .filter(|t| t.state == FlipState::FaceUp)
        .count();
    assert_eq!(matched, 2);
    assert_eq!(
        matched + face_up,
        s.tiles.len(),
        "every unmatched card is face up"
    );
}
