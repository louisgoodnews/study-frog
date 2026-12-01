#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Reads of the format comparison outcomes for the run tests (STORY-0260).

use studyfrog_service::session::VaultSession;

/// (item, format, correct, latency, run) of one logged outcome.
pub type Outcome = (u128, String, i64, Option<i64>, Option<u128>);

/// (item, format, correct, latency, run) of every outcome of `kind`, in the order logged.
pub fn outcomes(s: &VaultSession, kind: &str) -> Vec<Outcome> {
    let mut stmt = s
        .conn
        .prepare(
            "SELECT item_uid, format, first_try_correct, latency_ms, run_uid FROM format_outcome WHERE kind = ?1 ORDER BY id",
        )
        .unwrap();
    let rows = stmt
        .query_map([kind], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })
        .unwrap();
    rows.map(|row| {
        let (item, format, correct, latency, run) = row.unwrap();
        (
            item.parse().unwrap(),
            format,
            correct,
            latency,
            run.map(|r| r.parse().unwrap()),
        )
    })
    .collect()
}
