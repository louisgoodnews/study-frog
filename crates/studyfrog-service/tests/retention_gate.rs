#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Service integration tests for Phase 4 delayed-retention gate and `BUILTIN_RUNS` isolation.

use std::fs;
use std::path::PathBuf;

use studyfrog_report::retention_gate::DEFAULT_MIN_DELAY_DAYS;
use studyfrog_service::retention_gate::evaluate_mode_readiness;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::learn::{BUILTIN_RUNS, insert_learn_run};

struct TempDir {
    path: PathBuf,
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn make_vault(label: &str) -> (TempDir, VaultSession) {
    let path = std::env::temp_dir().join(format!("sf-phase4-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    let (session, _) = open_vault(&path.to_string_lossy()).unwrap();
    (TempDir { path }, session)
}

#[test]
fn learn_run_is_isolated_by_builtin_runs_and_gate_stays_practice_only_without_data() {
    let (_dir, session) = make_vault("gate");
    session
        .conn
        .execute(
            "INSERT INTO run (uid, mode, started_at_ms, state) VALUES ('000000000000000000000000R1', 'flip', 1000, 'finished')",
            [],
        )
        .unwrap();
    insert_learn_run(
        &session.conn,
        "000000000000000000000000R1",
        "survival",
        1,
        "hash",
        "toml",
    )
    .unwrap();

    let builtin_count: i64 = session
        .conn
        .query_row(
            &format!("SELECT COUNT(*) FROM run WHERE {BUILTIN_RUNS}"),
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        builtin_count, 0,
        "learn_run must not leak into BUILTIN_RUNS"
    );

    let report = evaluate_mode_readiness(&session, "survival", DEFAULT_MIN_DELAY_DAYS, 10).unwrap();
    assert!(!report.qualifies_for_schedule_update);
    assert_eq!(report.n_game, 0);
}
