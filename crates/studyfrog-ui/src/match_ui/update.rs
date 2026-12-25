//! The Match Mode update handler: it routes each message to its state change or worker effect.

use studyfrog_rehearsal::match_debrief::new_attempt_log;
use studyfrog_rehearsal::match_mode::match_session_new;
use studyfrog_service::match_pairs::MatchFilter;

use super::round::apply_round_action;
use super::{DEFAULT_PAIR_COUNT, MatchEffect, MatchMsg, MatchUiState, debrief, load, new_match_ui};
use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::State;

/// A fresh Match state with no pairs, for the given scope and filter, optionally still loading.
pub(crate) fn empty_match_ui(
    stack_path: Option<String>,
    filter: MatchFilter,
    loading: bool,
) -> MatchUiState {
    MatchUiState {
        session: match_session_new(&[], 0, 0),
        stack_path,
        filter,
        pair_count: DEFAULT_PAIR_COUNT,
        pool: Vec::new(),
        pairs_source: Vec::new(),
        entry_pool: Vec::new(),
        round_entries: Vec::new(),
        attempt_log: new_attempt_log(),
        debrief: None,
        round_seq: 0,
        loading,
        error: None,
        high_score: 0,
        recorded: false,
    }
}

/// Request loading real vault entries when entering `Screen::Match`.
pub fn request_load(state: &mut State) -> Vec<Effect> {
    let (stack_folder, filter) = match state.match_state.as_deref_mut() {
        Some(ms) => {
            ms.loading = true;
            ms.error = None;
            (ms.stack_path.clone(), ms.filter)
        }
        None => {
            state.match_state = Some(Box::new(empty_match_ui(None, MatchFilter::DueFirst, true)));
            (None, MatchFilter::DueFirst)
        }
    };
    vec![Effect::Match(MatchEffect::LoadEntries {
        stack_folder,
        filter,
    })]
}

/// Top-level update handler for `Msg::Match`.
pub fn update(state: &mut State, msg: MatchMsg) -> Vec<Effect> {
    let now_ms = (state.now * 1000.0) as u32;
    let seed = (state.wall_ms as u64) ^ ((now_ms as u64) << 16);
    let mut fx = Vec::new();
    match msg {
        MatchMsg::Leave => state.screen = crate::state::Screen::Home,
        MatchMsg::DrillMissed => return debrief::drill_missed(state),
        MatchMsg::Start(pairs) => {
            state.match_state = Some(Box::new(new_match_ui(pairs, now_ms, seed)));
            state.screen = crate::state::Screen::Match;
        }
        MatchMsg::StartFromVault => {
            state.screen = crate::state::Screen::Match;
            fx = request_load(state);
        }
        MatchMsg::PairsLoaded(res) => load::apply_pairs_loaded(state, res, now_ms, seed),
        MatchMsg::EntriesLoaded(res) => load::apply_entries_loaded(state, res, now_ms, seed),
        MatchMsg::SetScope(stack_folder) => {
            state
                .match_state
                .get_or_insert_with(|| Box::new(empty_match_ui(None, MatchFilter::DueFirst, true)))
                .stack_path = stack_folder;
            fx = request_load(state);
        }
        MatchMsg::SetFilter(filter) => {
            state
                .match_state
                .get_or_insert_with(|| Box::new(empty_match_ui(None, filter, true)))
                .filter = filter;
            fx = request_load(state);
        }
        MatchMsg::SetPairCount(_)
        | MatchMsg::NewRound
        | MatchMsg::SelectTile(_)
        | MatchMsg::Restart => {
            if let Some(ref mut ms) = state.match_state {
                apply_round_action(ms, &msg, now_ms, seed);
                if matches!(msg, MatchMsg::SelectTile(_)) {
                    fx.extend(debrief::record_effect(ms, state.wall_ms).map(Effect::Match));
                }
            }
        }
        MatchMsg::RoundRecorded(res) => {
            if let (Err(e), Some(ms)) = (res, state.match_state.as_deref_mut()) {
                ms.error = Some(label_args(
                    &state.lang,
                    "games-match-save-failed",
                    &[("error", &e)],
                ));
            }
        }
    }
    fx
}
