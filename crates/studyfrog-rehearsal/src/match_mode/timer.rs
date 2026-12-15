//! The Match Mode clock: advancing elapsed time and formatting it for display.

use super::{MatchModeSession, TileStatus};

/// Updates the monotonic timer and clears any expired mismatch feedback states.
pub fn update_match_timer(session: &mut MatchModeSession, current_t_ms: u32) {
    if !session.completed {
        let raw = current_t_ms.saturating_sub(session.start_t_ms);
        session.elapsed_ms = raw.saturating_add(session.penalty_ms);
    }
    for tile in &mut session.tiles {
        if matches!(tile.status, TileStatus::Mismatch { until_ms } if current_t_ms >= until_ms) {
            tile.status = TileStatus::Idle;
        }
    }
}

/// Formats elapsed time in milliseconds into `MM:SS.d` display format.
pub fn format_match_time(elapsed_ms: u32) -> String {
    let (m, s, t) = (
        elapsed_ms / 60_000,
        (elapsed_ms % 60_000) / 1000,
        (elapsed_ms % 1000) / 100,
    );
    format!("{m:02}:{s:02}.{t}")
}
