//! Bio recording service use-cases (`EPIC-078`, `STORY-0253`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use studyfrog_core::bio::{BioEvent, BioKind};
use studyfrog_core::time::UnixMs;
use studyfrog_md::ulid::{compose_ulid, format_ulid};
use studyfrog_report::bio::{
    BioCorrelation, BioReviewPoint, BioSummary, correlate_bio_with_reviews, summarize_bio,
};
use studyfrog_store::bio::{delete_bio_event as store_delete, insert_bio_event, list_bio_events};

use crate::create::IdSource;
use crate::session::{ServiceError, VaultSession};

/// Combined bio timeline, 24h summary, and review correlation snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct BioSnapshot {
    /// Recent bio events, newest first.
    pub events: Vec<BioEvent>,
    /// Rolling 24h and latest-event summary.
    pub summary: BioSummary,
    /// Accuracy correlation with recent hydration and meals.
    pub correlation: BioCorrelation,
}

/// Input for recording a new [`BioEvent`].
#[derive(Debug, Clone)]
pub struct NewBioEvent {
    /// Category of bio event.
    pub kind: BioKind,
    /// Event timestamp (or sleep start).
    pub at_ms: UnixMs,
    /// Optional end timestamp (e.g. sleep wake time).
    pub end_ms: Option<UnixMs>,
    /// Optional short label (meal/drink/quality).
    pub label: Option<String>,
    /// Optional amount or duration text.
    pub amount: Option<String>,
    /// Optional free-form note.
    pub note: Option<String>,
}

/// Record a new [`BioEvent`] in the active vault's SQLite database.
pub fn record_bio_event(
    session: &VaultSession,
    input: NewBioEvent,
    ids: IdSource,
) -> Result<BioEvent, ServiceError> {
    let ev = BioEvent {
        uid: compose_ulid(ids.now_ms, ids.random),
        kind: input.kind,
        at_ms: input.at_ms,
        end_ms: input.end_ms,
        label: input.label,
        amount: input.amount,
        note: input.note,
    };
    insert_bio_event(&session.conn, &ev).map_err(|e| ServiceError::Invalid(e.to_string()))?;
    Ok(ev)
}

/// Delete a recorded [`BioEvent`] by its ULID string.
pub fn delete_bio_event(session: &VaultSession, uid_str: &str) -> Result<bool, ServiceError> {
    store_delete(&session.conn, uid_str).map_err(|e| ServiceError::Invalid(e.to_string()))
}

/// Load recent bio events, 24h summary, and review-accuracy correlations.
pub fn load_bio_snapshot(session: &VaultSession, now: UnixMs) -> Result<BioSnapshot, ServiceError> {
    let events = list_bio_events(&session.conn, None, 100)
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let summary = summarize_bio(&events, now.0);
    let reviews = load_recent_reviews(session)?;
    let correlation = correlate_bio_with_reviews(&events, &reviews);
    Ok(BioSnapshot {
        events,
        summary,
        correlation,
    })
}

/// Loads the most recent review points of the vault, newest first, for the bio report.
fn load_recent_reviews(session: &VaultSession) -> Result<Vec<BioReviewPoint>, ServiceError> {
    let mut stmt = session
        .conn
        .prepare("SELECT at_ms, rating FROM review ORDER BY at_ms DESC LIMIT 500")
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        .map_err(|e| ServiceError::Invalid(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        let (at_ms, rating) = row.map_err(|e| ServiceError::Invalid(e.to_string()))?;
        out.push(BioReviewPoint {
            at_ms,
            recalled: rating > 1,
            latency_ms: 0,
        });
    }
    Ok(out)
}

/// Format a [`BioEvent`]'s ULID for UI actions (such as delete).
pub fn bio_uid_string(ev: &BioEvent) -> String {
    format_ulid(ev.uid)
}
