//! Scoring a Match Mode session from its matches, streak, speed and penalties.

use super::MatchModeSession;

/// Computes the match score based on matched pairs, streak, speed, and penalties.
pub fn compute_match_score(session: &MatchModeSession) -> u32 {
    let total_pairs = session.tiles.len() / 2;
    if total_pairs == 0 {
        return 0;
    }
    let matched = (total_pairs.saturating_sub(session.pairs_remaining) as u32) * 1000;
    let streak = session.best_streak * 250;
    let penalty = session.mismatches * 200;
    let speed = if session.completed {
        60_000u32.saturating_sub(session.elapsed_ms) / 12
    } else {
        0
    };
    let min = if session.completed { 100 } else { 0 };
    matched
        .saturating_add(streak)
        .saturating_add(speed)
        .saturating_sub(penalty)
        .max(min)
}
