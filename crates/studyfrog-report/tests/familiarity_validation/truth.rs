//! A simulated learner whose true chance of recall is known, for checking familiarity against it.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

/// Items of a simulated learner on a fixed schedule, with their true probability of recall on day 200: the same rules as
/// `simulate_history`, kept here so the memory state can be read.
pub(super) fn learner(seed: u64) -> Vec<(Vec<FamEvent>, f32)> {
    // Each item with its true probability of recall on day 200.
    use studyfrog_core::memory::MemState;
    use studyfrog_srs::fsrs::{initial_state, interval_days, next_state, retrievability};
    let p = params_default();
    let mut rng = seed;
    let mut next = move || {
        rng = rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    };
    let rating = |ok: bool, roll: f32| match (ok, roll) {
        (false, _) => Rating::Again,
        (true, r) if r < 0.1 => Rating::Hard,
        (true, r) if r < 0.9 => Rating::Good,
        (true, _) => Rating::Easy,
    };
    let mut items: Vec<(MemState, i64, i64, Vec<FamEvent>)> = Vec::new();
    for d in 0..200_i64 {
        for it in &mut items {
            if it.2 > d {
                continue;
            }
            let r = retrievability(&it.0, (d - it.1) as f32, &p);
            let rt = rating(next() < r, next());
            it.0 = next_state(&it.0, rt, (d - it.1) as f32, &p);
            (it.1, it.2) = (d, d + i64::from(interval_days(&it.0, &p)));
            it.3.push(FamEvent::Rating {
                at: UnixMs(d * DAY),
                rating: rt,
                answer_ms: None,
                expected_ms: None,
            });
        }
        for _ in 0..20 {
            let rt = rating(true, next());
            let st = initial_state(rt, &p);
            let ev = FamEvent::Rating {
                at: UnixMs(d * DAY),
                rating: rt,
                answer_ms: None,
                expected_ms: None,
            };
            items.push((st, d, d + i64::from(interval_days(&st, &p)), vec![ev]));
        }
    }
    items
        .into_iter()
        .map(|(st, last, _, ev)| (ev, retrievability(&st, (200 - last) as f32, &p)))
        .collect()
}
