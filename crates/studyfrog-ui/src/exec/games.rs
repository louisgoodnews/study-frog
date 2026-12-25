//! Execute Phase 2 loader and Guardrail G2 Blitz eligibility effects (`EPIC-079`, `EPIC-080`).

use studyfrog_core::time::UnixMs;
use studyfrog_service::encode_items::{DEFAULT_ENCODE_LIMIT, load_encode_items};
use studyfrog_service::game_pool::{
    check_scope_blitz_eligibility, load_quiz_grid_cells, load_sequence_steps, load_survival_items,
};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::games::{Phase2Kind, Phase2Loaded, Phase2Msg};

/// Load items for a Phase 2 mode on the background worker.
pub fn load_phase2(w: &Worker, kind: Phase2Kind, stack: Option<String>, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let payload = match &w.session {
        None => {
            let err = crate::view::help::tr("ui-exec-no-vault");
            match kind {
                Phase2Kind::EncodeGate => Phase2Loaded::Encode(Err(err)),
                Phase2Kind::Survival => Phase2Loaded::Survival(Err(err)),
                Phase2Kind::Sequence => Phase2Loaded::Sequence(Err(err)),
                Phase2Kind::QuizGrid => Phase2Loaded::QuizGrid(Err(err)),
            }
        }
        Some(s) => match kind {
            Phase2Kind::EncodeGate => Phase2Loaded::Encode(
                load_encode_items(s, stack.as_deref(), now, DEFAULT_ENCODE_LIMIT)
                    .map_err(|e| e.to_string()),
            ),
            Phase2Kind::Survival => Phase2Loaded::Survival(
                load_survival_items(s, stack.as_deref(), now, 12).map_err(|e| e.to_string()),
            ),
            Phase2Kind::Sequence => Phase2Loaded::Sequence(
                load_sequence_steps(s, stack.as_deref(), now, 5, (now.0 as u64) ^ 0xA5A5_5A5A)
                    .map_err(|e| e.to_string()),
            ),
            Phase2Kind::QuizGrid => Phase2Loaded::QuizGrid(
                load_quiz_grid_cells(s, stack.as_deref(), now, 9).map_err(|e| e.to_string()),
            ),
        },
    };
    Msg::Phase2(Phase2Msg::Loaded(payload))
}

/// Check Guardrail G2 `Blitz` eligibility on the current scope.
pub fn check_blitz(w: &Worker, stack: Option<String>, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let res = match &w.session {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => {
            check_scope_blitz_eligibility(s, stack.as_deref(), now).map_err(|e| e.to_string())
        }
    };
    Msg::Phase2(Phase2Msg::BlitzChecked(res))
}
