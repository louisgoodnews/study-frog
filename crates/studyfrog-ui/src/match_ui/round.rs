//! Restarts a Match round with a fresh shuffle, and applies the messages that change the round. Pure.

use studyfrog_rehearsal::match_mode::match_session_new;

use super::{MatchMsg, MatchUiState, debrief, handle_select_tile, load};

/// Restarts the match drill using the existing round's pairs with a fresh shuffle.
pub fn handle_restart(state: &mut MatchUiState, now_ms: u32, seed: u64) {
    debrief::reset_round_tracking(state);
    state.round_seq = state.round_seq.wrapping_add(1);
    let mixed = seed ^ state.round_seq.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    state.session = match_session_new(&state.pairs_source, now_ms, mixed);
}

/// Applies a message that deals, taps, restarts or resizes the round. Other messages change nothing.
pub(super) fn apply_round_action(ms: &mut MatchUiState, msg: &MatchMsg, now_ms: u32, seed: u64) {
    match msg {
        MatchMsg::NewRound => load::deal_from_pool(ms, now_ms, seed),
        MatchMsg::SelectTile(idx) => handle_select_tile(ms, *idx, now_ms),
        MatchMsg::Restart => handle_restart(ms, now_ms, seed),
        MatchMsg::SetPairCount(c) => {
            ms.pair_count = if *c <= 4 {
                4
            } else if *c <= 6 {
                6
            } else {
                8
            };
            load::deal_from_pool(ms, now_ms, seed);
        }
        _ => {}
    }
}
