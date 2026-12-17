use super::*;

#[test]
#[ignore]
pub(super) fn a_large_vault_keeps_the_starting_difficulty_cheap() {
    let n = large_n();
    let t = Instant::now();
    let dir = build(n);
    println!(
        "build {n} cards, {} reviews: {:?}",
        n * REVIEWS_PER_ITEM as usize,
        t.elapsed()
    );

    let t = Instant::now();
    let (session, _) = open_vault(dir.to_str().unwrap()).unwrap();
    println!("open (index) {:?}", t.elapsed());
    drop(session);

    let (mut session, _) = open_vault(dir.to_str().unwrap()).unwrap();
    for _ in 0..3 {
        let t = Instant::now();
        let rows = first_review_timings(&session.conn).unwrap();
        println!(
            "first_review_timings: {} rows in {:?}",
            rows.len(),
            t.elapsed()
        );
    }
    let t = Instant::now();
    let observed = observed_difficulties(&session.conn).unwrap();
    println!(
        "observed_difficulties: {} in {:?}",
        observed.len(),
        t.elapsed()
    );

    let on = vault_settings_default();
    let mut off = vault_settings_default();
    off.calibrated_start = false;
    let half = NEW_CARDS / 2;
    for (label, settings, first) in [
        ("calibrated on", &on, n),
        ("calibrated off", &off, n + half),
    ] {
        let t = Instant::now();
        for k in 0..half {
            let item = Uid(1_000 + (first + k) as u128);
            rate_new(
                &mut session.conn,
                item,
                settings,
                START + 90 * DAY + k as i64,
            );
        }
        println!(
            "{half} new-card first ratings, {label}: {:?} total",
            t.elapsed()
        );
    }
    let stored =
        studyfrog_store::schedule::load_mem_state(&session.conn, Uid(1_000 + n as u128)).unwrap();
    println!("a new card's stored starting state (calibrated on): {stored:?}");
    let _ = fs::remove_dir_all(&dir);
}
