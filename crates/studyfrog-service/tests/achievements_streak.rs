#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The streak achievement counts local days, so the time zone decides whether two reviews are two days.

mod achievements_common;

use achievements_common::*;

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::achievements::check_achievements;
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

#[test]
fn the_streak_follows_the_local_day() {
    let d = vault(
        "streak",
        Some(
            "[[achievement]]\nid = \"streak-2\"\ntitle = \"Two days\"\nscope = \"global\"\nmetric = \"streak_days\"\nthreshold = 2\n",
        ),
    );
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    // 23:00 UTC on day 0 and 00:30 UTC on day 1 are the same local day at UTC-2 ... and two days at UTC.
    let late = T0 - T0.rem_euclid(DAY) + 23 * 3_600_000;
    for (item, at) in [(10, late), (11, late + 5_400_000)] {
        let (r, mem) = apply_rating(None, Uid(item), Rating::Good, UnixMs(at), &params_default());
        insert_review(&s.conn, &r).unwrap();
        save_mem_state(&s.conn, Uid(item), &mem).unwrap();
    }
    let now = UnixMs(late + 5_400_000);
    assert_eq!(
        check_achievements(&mut s, now, 0).unwrap().entries[0].value,
        2,
        "UTC: two calendar days"
    );
    assert_eq!(
        check_achievements(&mut s, now, -120).unwrap().entries[0].value,
        1,
        "UTC-2: one local day"
    );
}
