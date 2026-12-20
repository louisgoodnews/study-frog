//! Moves an item's next due date to where its familiarity says, for the FSRS and the SM-2 scheduler.

use rusqlite::Connection;
use studyfrog_core::review::Rating;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_srs::familiarity::{
    FactorParams, before_deadline, factor_params_default, familiarity_factor, interval_days_with,
    scaled_interval_days,
};
use studyfrog_srs::fsrs::interval_days;
use studyfrog_srs::params::Params;
use studyfrog_store::error::StoreError;
use studyfrog_store::schedule::{StoredMem, StoredSm2};
use studyfrog_store::settings::ItemHome;

use super::after::familiarity_after;
use super::exam::{DAY_MS, days_to_deadline};
use crate::rehearse::RatingTiming;

/// The Unix time that is a whole number of days after `now`.
fn due_in(now: UnixMs, days: u32) -> UnixMs {
    UnixMs(now.0 + i64::from(days) * DAY_MS)
}

/// Whether familiarity tempers this item's intervals: not switched off for its stack, and a strength above 0.
fn enabled(vault: &VaultSettings, home: Option<&ItemHome>) -> bool {
    home.and_then(|h| h.familiarity).unwrap_or(true) && vault.familiarity_strength > 0.0
}

/// The familiarity factor parameters: the defaults, with the strength the vault sets.
fn factor_params(vault: &VaultSettings) -> FactorParams {
    FactorParams {
        strength: vault.familiarity_strength,
        ..factor_params_default()
    }
}

/// Put the FSRS item's next due date where its familiarity says. A no-op when familiarity is off for it.
pub fn retime_fsrs(
    conn: &Connection,
    mem: &mut StoredMem,
    given: (Uid, Rating, Option<RatingTiming>, bool),
    (params, vault, home): (&Params, &VaultSettings, Option<&ItemHome>),
) -> Result<(), StoreError> {
    if !enabled(vault, home) {
        return Ok(());
    }
    let now = mem.last_review;
    let Some((fam, reviews)) =
        familiarity_after(conn, home, (given.0, given.1, given.2, given.3, now))?
    else {
        return Ok(());
    };
    let factor = familiarity_factor(fam, mem.state.stability, reviews, &factor_params(vault));
    let base = interval_days(&mem.state, params);
    let days = interval_days_with(&mem.state, factor, params);
    mem.due = due_in(
        now,
        before_deadline(days, base, days_to_deadline(conn, home, now)?),
    );
    Ok(())
}

/// The same for an SM-2 item: the stored interval stays, only the due date moves.
pub fn retime_sm2(
    conn: &Connection,
    stored: &mut StoredSm2,
    given: (Uid, Rating, Option<RatingTiming>, bool),
    (vault, home): (&VaultSettings, Option<&ItemHome>),
) -> Result<(), StoreError> {
    if !enabled(vault, home) {
        return Ok(());
    }
    let now = stored.last_review;
    let Some((fam, reviews)) =
        familiarity_after(conn, home, (given.0, given.1, given.2, given.3, now))?
    else {
        return Ok(());
    };
    let base = stored.state.interval_days;
    let factor = familiarity_factor(fam, base as f32, reviews, &factor_params(vault));
    let days = scaled_interval_days(base, factor, vault.maximum_interval_days);
    stored.due = due_in(
        now,
        before_deadline(days, base, days_to_deadline(conn, home, now)?),
    );
    Ok(())
}
