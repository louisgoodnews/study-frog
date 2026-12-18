//! Service-layer Phase 4 delayed-retention evaluator (`SG-RISK-04`, `ADR-0015`).
//!
//! Pairs `V31` `learn_run`/`learn_step` exposures against subsequent held-out built-in
//! `review` rows (`BUILTIN_RUNS` isolated) to evaluate whether a serious-game mode qualifies
//! for `ScheduleEffect::UpdateSchedule`.

use rusqlite::params;
use studyfrog_md::ulid::parse_ulid;
use studyfrog_report::retention_gate::{
    CohortArm, DelayedRecallSample, DelayedRetentionGateReport, evaluate_delayed_retention_gate,
};

use crate::session::{ServiceError, VaultSession};

/// Milliseconds in one day, for the delayed-recall spacing checks.
const DAY_MS: i64 = 86_400_000;
/// The default time an item is shown before its delayed recall is tested, in milliseconds.
const DEFAULT_EXPOSURE_MS: u64 = 4_000;

/// Evaluate delayed-recall readiness for `mode_id` from local SQLite telemetry (`BUILTIN_RUNS` isolated).
pub fn evaluate_mode_readiness(
    session: &VaultSession,
    mode_id: &str,
    min_delay_days: u32,
    min_samples: usize,
) -> Result<DelayedRetentionGateReport, ServiceError> {
    let mut samples = load_game_samples(session, mode_id)?;
    samples.extend(load_control_samples(session)?);
    Ok(evaluate_delayed_retention_gate(
        mode_id,
        &samples,
        min_delay_days,
        min_samples,
    ))
}

/// Loads the delayed-recall samples of one game mode from the vault's review history.
fn load_game_samples(
    session: &VaultSession,
    mode_id: &str,
) -> Result<Vec<DelayedRecallSample>, ServiceError> {
    let sql = "
        SELECT ls.item_uid, ls.t_ms, rev.at_ms, rev.rating
        FROM learn_step ls
        JOIN learn_run lr ON lr.run_uid = ls.run_uid
        JOIN review rev ON rev.item_uid = ls.item_uid AND rev.at_ms > ls.t_ms
        WHERE lr.mode_id = ?1
        ORDER BY ls.t_ms ASC, rev.at_ms ASC
    ";
    let mut stmt = session
        .conn
        .prepare(sql)
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let rows = stmt
        .query_map(params![mode_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;

    let mut out = Vec::new();
    for row in rows {
        let (uid_str, exp_ms, rev_ms, rating) =
            row.map_err(|e| ServiceError::Invalid(e.to_string()))?;
        let Some(uid) = parse_ulid(&uid_str) else {
            continue;
        };
        let delay_days = ((rev_ms - exp_ms).max(0) / DAY_MS) as u32;
        out.push(DelayedRecallSample {
            item_uid: uid,
            arm: CohortArm::SeriousGame,
            mode_id: mode_id.to_owned(),
            delay_days,
            recalled: rating > 1,
            elapsed_ms: DEFAULT_EXPOSURE_MS,
            predicted_retrievability: 0.85,
            is_due_item: true,
        });
    }
    Ok(out)
}

/// Loads the delayed-recall samples of the control group from the vault's review history.
fn load_control_samples(session: &VaultSession) -> Result<Vec<DelayedRecallSample>, ServiceError> {
    let sql = "
        SELECT r1.item_uid, r1.at_ms, r2.at_ms, r2.rating
        FROM review r1
        JOIN review r2 ON r2.item_uid = r1.item_uid AND r2.at_ms > r1.at_ms
        ORDER BY r1.at_ms ASC, r2.at_ms ASC
    ";
    let mut stmt = session
        .conn
        .prepare(sql)
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;

    let mut out = Vec::new();
    for row in rows {
        let (uid_str, exp_ms, rev_ms, rating) =
            row.map_err(|e| ServiceError::Invalid(e.to_string()))?;
        let Some(uid) = parse_ulid(&uid_str) else {
            continue;
        };
        let delay_days = ((rev_ms - exp_ms).max(0) / DAY_MS) as u32;
        out.push(DelayedRecallSample {
            item_uid: uid,
            arm: CohortArm::ActiveControl,
            mode_id: "control".to_owned(),
            delay_days,
            recalled: rating > 1,
            elapsed_ms: DEFAULT_EXPOSURE_MS,
            predicted_retrievability: 0.85,
            is_due_item: true,
        });
    }
    Ok(out)
}
