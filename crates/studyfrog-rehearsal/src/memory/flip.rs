//! Flipping a Memory Mode tile: opening a turn, then matching or mismatching a pair.

use crate::memory_deck::{FlipState, MemoryTile};

use super::outcome::{FlipError, MemoryOutcome};
use super::session::MemorySession;

/// True when the session has tiles and every one of them is matched.
fn is_complete(s: &MemorySession) -> bool {
    !s.tiles.is_empty() && s.tiles.iter().all(|t| t.state == FlipState::Matched)
}

/// A copy of the session's tiles with the tile at `idx` set to `state`.
fn with_state(s: &MemorySession, idx: usize, state: FlipState) -> Vec<MemoryTile> {
    let mut tiles = s.tiles.clone();
    tiles[idx].state = state;
    tiles
}

/// Turn a face-up tile over. The first flip of a turn opens it; the second resolves the turn: a
/// matching pair is removed, a mismatch stays visible for the display delay.
pub fn flip_tile(s: &MemorySession, idx: usize) -> Result<MemorySession, FlipError> {
    if s.outcome.is_some() {
        return Err(FlipError::Finished);
    }
    if s.mismatch.is_some() {
        return Err(FlipError::Blocked);
    }
    let tile = s.tiles.get(idx).ok_or(FlipError::NoSuchTile)?;
    if tile.state != FlipState::FaceDown {
        return Err(FlipError::NotFaceDown);
    }
    let mut next = s.clone();
    let Some(first) = s.open else {
        next.tiles = with_state(s, idx, FlipState::FaceUp);
        next.open = Some(idx);
        return Ok(next);
    };
    next.moves += 1;
    next.open = None;
    if s.tiles[first].pair == tile.pair {
        next.tiles = with_state(s, idx, FlipState::Matched);
        next.tiles[first].state = FlipState::Matched;
        next.streak += 1;
        next.best_streak = next.best_streak.max(next.streak);
        if is_complete(&next) {
            next.outcome = Some(MemoryOutcome::Completed {
                elapsed_ms: s.elapsed_ms,
            });
        }
    } else {
        next.tiles = with_state(s, idx, FlipState::MismatchWait);
        next.tiles[first].state = FlipState::MismatchWait;
        next.streak = 0;
        next.mismatch = Some((first, idx));
        next.mismatch_until_ms = s.elapsed_ms.saturating_add(s.mismatch_delay_ms);
    }
    Ok(next)
}
