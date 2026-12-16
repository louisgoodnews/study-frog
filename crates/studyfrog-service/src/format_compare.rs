//! The opt-in format comparison of a deck (STORY-0260). The switch is the user's own choice in `_stack.toml` and is
//! off unless set. Assignment is seeded and logged; outcomes are logged as first-try results. The clock and the seed
//! are passed in, so every call is deterministic in tests.

use std::path::Path;

use studyfrog_config::retention_edit::with_setting_line;
use studyfrog_config::stack::{STACK_CONFIG_FILE, parse_stack_settings};
use studyfrog_core::format_compare::{COMPARED_FORMATS, ComparedFormat, assign_formats};
use studyfrog_core::uid::Uid;
use studyfrog_report::format_compare::{comparison_lines, comparison_lines_for};
use studyfrog_store::format_compare::{
    Assigned, OutcomeKind, insert_assignments, insert_outcome, load_assignments, load_outcomes,
};

use crate::session::{ServiceError, VaultInfo, VaultSession, vault_info};

pub use self::plan::{plan_run_formats, run_formats_of};

pub mod convert;
mod plan;

/// Whether the comparison is on for the deck at `folder`. Off when the file is missing, unreadable or invalid.
pub fn comparison_on(root: &Path, folder: &str) -> bool {
    let path = root.join(folder).join(STACK_CONFIG_FILE);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_stack_settings(&text).ok())
        .and_then(|s| s.format_comparison)
        .unwrap_or(false)
}

/// Turn the comparison on or off for the deck at `folder`, keep the rest of its `_stack.toml`, and reindex.
pub fn set_format_comparison(
    session: &mut VaultSession,
    folder: &str,
    on: bool,
) -> Result<VaultInfo, ServiceError> {
    let path = session.root.join(folder).join(STACK_CONFIG_FILE);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let line = format!("format_comparison = {on}");
    let edited = with_setting_line(&text, "format_comparison", line, None);
    std::fs::write(&path, edited)
        .map_err(|e| ServiceError::Io(format!("{}: {e}", path.display())))?;
    studyfrog_store::reindex::reindex(&mut session.conn, &session.root)
        .map_err(ServiceError::Store)?;
    vault_info(&session.root, &session.conn)
}

/// Assign formats to the deck's items that have none yet, seeded with `seed` and logged with it. Items already
/// assigned keep their format. Returns every logged assignment of the deck, or `None` when the comparison is off
/// (nothing is assigned then).
pub fn assign_deck(
    session: &VaultSession,
    folder: &str,
    items: &[Uid],
    seed: u64,
    now_ms: i64,
) -> Result<Option<Vec<Assigned>>, ServiceError> {
    if !comparison_on(&session.root, folder) {
        return Ok(None);
    }
    let have = load_assignments(&session.conn, folder).map_err(ServiceError::Store)?;
    let assigned: Vec<Uid> = have.iter().map(|a| a.item).collect();
    let fresh: Vec<Uid> = items
        .iter()
        .copied()
        .filter(|i| !assigned.contains(i))
        .collect();
    let rows = assign_formats(&fresh, &COMPARED_FORMATS, seed);
    insert_assignments(&session.conn, folder, &rows, seed, now_ms).map_err(ServiceError::Store)?;
    load_assignments(&session.conn, folder)
        .map(Some)
        .map_err(ServiceError::Store)
}

/// Log whether an item was right on the first try in its assigned format. Returns `false` and logs nothing when the
/// comparison is off for the deck.
pub fn record_first_try(
    session: &VaultSession,
    folder: &str,
    item: Uid,
    format: ComparedFormat,
    correct: bool,
    now_ms: i64,
) -> Result<bool, ServiceError> {
    if !comparison_on(&session.root, folder) {
        return Ok(false);
    }
    insert_outcome(&session.conn, folder, item, format, correct, now_ms)
        .map_err(ServiceError::Store)?;
    Ok(true)
}

/// The first-try comparison of every pair of formats for the deck, as (key, copy) rows. Copy gives no figure below
/// the sample minimum.
pub fn comparison_copy(
    session: &VaultSession,
    folder: &str,
) -> Result<Vec<(String, String)>, ServiceError> {
    let outcomes =
        load_outcomes(&session.conn, folder, OutcomeKind::FirstTry).map_err(ServiceError::Store)?;
    Ok(comparison_lines(&outcomes))
}

/// The delayed-recall comparison of every pair of formats for the deck, as (key, copy) rows, with the same rules
/// as `comparison_copy`.
pub fn delayed_copy(
    session: &VaultSession,
    folder: &str,
) -> Result<Vec<(String, String)>, ServiceError> {
    let outcomes =
        load_outcomes(&session.conn, folder, OutcomeKind::Delayed).map_err(ServiceError::Store)?;
    Ok(comparison_lines_for(&outcomes, "delayed recall accuracy"))
}
