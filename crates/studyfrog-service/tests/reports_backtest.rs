#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Reports on longer histories: a backtest on the vault's own reviews, and an empty vault.

mod reports_common;

use reports_common::*;

use studyfrog_core::review::Review;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::simulate::{SimConfig, simulate_history};
use studyfrog_service::reports::{FORECAST_DAYS, build_reports};
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::insert_review;

#[test]
fn a_long_history_is_backtested_on_itself() {
    let d = vault("long");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let history = simulate_history(
        &SimConfig {
            seed: 3,
            days: 150,
            new_per_day: 12,
            miss_percent: 10,
        },
        &params_default(),
    );
    let tx = s.conn.transaction().unwrap();
    let mut last = std::collections::HashMap::new();
    for r in &history {
        let elapsed = last
            .insert(r.item, r.day)
            .map_or(0.0, |d| (r.day - d) as f32);
        let review = Review {
            item: Uid(u128::from(r.item) + 100),
            rating: r.rating,
            at: UnixMs(T0 + r.day * DAY),
            elapsed_days: elapsed,
        };
        insert_review(&tx, &review).unwrap();
    }
    tx.commit().unwrap();
    let r = build_reports(&s, UnixMs(T0 + 150 * DAY), 0).unwrap();
    assert_eq!(r.reviews, history.len());
    assert!(!r.backtest.simulated, "enough real history");
    let e = r.backtest.error.unwrap();
    assert!(e.weekly_error < 0.4, "{e:?}");
    assert!(r.retention.iter().any(|b| b.reviews > 100));
}

#[test]
fn an_empty_vault_reports_nothing_without_failing() {
    let d = vault("empty");
    let (s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let r = build_reports(&s, UnixMs(T0), 0).unwrap();
    assert_eq!((r.reviews, r.latency, r.by_mark.len()), (0, None, 0));
    assert_eq!(r.forecast, vec![0.0; FORECAST_DAYS]);
    assert!(r.retention.iter().all(|b| b.reviews == 0));
}
