//! The Guardrail G2 eligibility check for `Blitz`, counted over the items in scope.

use studyfrog_core::time::UnixMs;
use studyfrog_rehearsal::blitz_gate::{BlitzEligibility, check_blitz_eligibility};

use crate::library_rows::load_library_rows;
use crate::match_pairs::in_scope;
use crate::session::{ServiceError, VaultSession};

/// Evaluate Guardrail G2 `Blitz` eligibility on the current scope (`New` vs `Learned` counts).
pub fn check_scope_blitz_eligibility(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
) -> Result<BlitzEligibility, ServiceError> {
    let rows = load_library_rows(session, now)?;
    let mut new_count = 0usize;
    let mut learned_count = 0usize;
    for item in rows {
        if !in_scope(&item, stack_folder) {
            continue;
        }
        if item.row.reviews == 0 {
            new_count += 1;
        } else {
            learned_count += 1;
        }
    }
    Ok(check_blitz_eligibility(new_count, learned_count))
}
