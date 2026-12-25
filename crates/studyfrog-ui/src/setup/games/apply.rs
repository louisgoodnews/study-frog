//! Applying a phase-two message to the games setup: the sessions and their progress.

use super::{
    Phase2Msg, chosen_stack, map_done, map_encode, map_quiz, map_sequence, map_survival,
    put_session, with_notice,
};
use crate::effect::{Effect, EffectBrowse};
use crate::model::ui_language::{label_args, label_count_args};
use crate::state::{NoticeKind, State};
use studyfrog_rehearsal::blitz_gate::BlitzEligibility;
use studyfrog_rehearsal::encode_gate::{
    proceed_to_gate, reveal_scaffold, skip_encode_phase, submit_gate_result,
};
use studyfrog_rehearsal::quiz_grid::{answer_cell, pick_cell, reveal_cell};
use studyfrog_rehearsal::sequence::{submit_sequence, swap_sequence};
use studyfrog_rehearsal::survival::{rate_survival, reveal_survival};

/// Applies one Phase 2 message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: Phase2Msg) -> Vec<Effect> {
    match msg {
        Phase2Msg::Start(kind) => vec![Effect::Browse(EffectBrowse::LoadPhase2(
            kind,
            chosen_stack(state),
        ))],
        Phase2Msg::Loaded(payload) => {
            crate::setup::games_load::loaded(state, payload);
            Vec::new()
        }
        Phase2Msg::EncodeReveal => map_done(|| map_encode(state, reveal_scaffold)),
        Phase2Msg::EncodeProceed => map_done(|| map_encode(state, proceed_to_gate)),
        Phase2Msg::EncodeSubmit(ok) => {
            map_encode(state, |s| submit_gate_result(s, ok));
            Vec::new()
        }
        Phase2Msg::EncodeSkip => {
            map_encode(state, skip_encode_phase);
            put_session(state, None);
            Vec::new()
        }
        Phase2Msg::SurvivalReveal => map_done(|| map_survival(state, reveal_survival)),
        Phase2Msg::SurvivalRate(ok) => {
            map_survival(state, |s| rate_survival(s, ok));
            Vec::new()
        }
        Phase2Msg::SequenceSwap(a, b) => {
            map_sequence(state, |s| swap_sequence(s, a, b));
            Vec::new()
        }
        Phase2Msg::SequenceSubmit => map_done(|| map_sequence(state, submit_sequence)),
        Phase2Msg::QuizPick(idx) => map_done(|| map_quiz(state, |s| pick_cell(s, idx))),
        Phase2Msg::QuizReveal => map_done(|| map_quiz(state, reveal_cell)),
        Phase2Msg::QuizAnswer(ok) => map_done(|| map_quiz(state, |s| answer_cell(s, ok))),
        Phase2Msg::DrillMissed(_) => {
            put_session(state, None);
            Vec::new()
        }
        Phase2Msg::CheckBlitz => vec![Effect::Browse(EffectBrowse::CheckBlitz(chosen_stack(
            state,
        )))],
        Phase2Msg::BlitzChecked(res) => {
            match res {
                Ok(BlitzEligibility::Allowed {
                    learned_count,
                    excluded_new_count,
                }) => {
                    let learned = label_count_args(
                        &state.lang,
                        "games-blitz-learned",
                        "n",
                        learned_count,
                        &[],
                    );
                    let excluded = label_count_args(
                        &state.lang,
                        "games-blitz-excluded",
                        "n",
                        excluded_new_count,
                        &[],
                    );
                    let text = label_args(
                        &state.lang,
                        "games-blitz-ready",
                        &[("learned", &learned), ("excluded", &excluded)],
                    );
                    with_notice(state, text, NoticeKind::Info);
                }
                Ok(BlitzEligibility::Refused { reason }) => {
                    with_notice(state, reason, NoticeKind::Info)
                }
                Err(e) => with_notice(state, e, NoticeKind::Error),
            }
            Vec::new()
        }
        Phase2Msg::Close => {
            put_session(state, None);
            Vec::new()
        }
    }
}
