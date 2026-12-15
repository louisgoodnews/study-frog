//! Selecting tiles: pairing two tiles, and the outcome of each selection.

use super::timer::update_match_timer;
use super::{MatchModeSession, MatchOutcome, TileStatus};

/// Resolve a pair of selected tiles: a match completes or extends the streak, a mismatch adds a penalty.
fn handle_pair(s: &mut MatchModeSession, a: usize, b: usize, now: u32) -> MatchOutcome {
    if s.tiles[a].pair_id == s.tiles[b].pair_id {
        s.tiles[a].status = TileStatus::Matched;
        s.tiles[b].status = TileStatus::Matched;
        s.streak = s.streak.saturating_add(1);
        s.best_streak = s.best_streak.max(s.streak);
        s.pairs_remaining = s.pairs_remaining.saturating_sub(1);
        if s.pairs_remaining == 0 {
            s.completed = true;
            s.elapsed_ms = now
                .saturating_sub(s.start_t_ms)
                .saturating_add(s.penalty_ms);
            MatchOutcome::Completed {
                total_time_ms: s.elapsed_ms,
                best_streak: s.best_streak,
            }
        } else {
            MatchOutcome::Matched {
                pair_id: s.tiles[b].pair_id,
                streak: s.streak,
            }
        }
    } else {
        s.streak = 0;
        s.mismatches = s.mismatches.saturating_add(1);
        s.penalty_ms = s.penalty_ms.saturating_add(1000);
        s.elapsed_ms = s.elapsed_ms.saturating_add(1000);
        let until = now.saturating_add(1000);
        s.tiles[a].status = TileStatus::Mismatch { until_ms: until };
        s.tiles[b].status = TileStatus::Mismatch { until_ms: until };
        MatchOutcome::Mismatch { penalty_ms: 1000 }
    }
}

/// Handles user tile selection at the given timestamp.
pub fn select_tile(
    session: &mut MatchModeSession,
    tile_idx: usize,
    current_t_ms: u32,
) -> MatchOutcome {
    if session.completed || tile_idx >= session.tiles.len() {
        return MatchOutcome::Ignored;
    }
    update_match_timer(session, current_t_ms);
    if session.tiles[tile_idx].status == TileStatus::Matched {
        return MatchOutcome::Ignored;
    }
    for tile in &mut session.tiles {
        if matches!(tile.status, TileStatus::Mismatch { .. }) {
            tile.status = TileStatus::Idle;
        }
    }
    match session.selected_first {
        None => {
            session.tiles[tile_idx].status = TileStatus::Selected;
            session.selected_first = Some(tile_idx);
            MatchOutcome::Selected(tile_idx)
        }
        Some(first) if first == tile_idx => {
            session.tiles[tile_idx].status = TileStatus::Idle;
            session.selected_first = None;
            MatchOutcome::Deselected
        }
        Some(first) => {
            session.selected_first = None;
            handle_pair(session, first, tile_idx, current_t_ms)
        }
    }
}
