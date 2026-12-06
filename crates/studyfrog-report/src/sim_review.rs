//! The per-card step of the simulation: a due review or a first learning, its rating, and its next due day
//! (STORY-0105). Split from `sim_engine` to keep that module under the line limit.

use studyfrog_core::review::Rating;
use studyfrog_srs::fsrs::{initial_state, interval_days, next_state};
use studyfrog_srs::params::Params;
use studyfrog_srs::sm2::{sm2_initial, sm2_next};

use crate::sim_engine::{MATURE_DAYS, recall_on, stability_of};
use crate::sim_types::{DayCount, Pace, RatingMix, SimCard, SimMemory, SimSetup, pace_default};
use crate::simulate::next_random;

/// The rating of one answer: a miss is `Again`, a recall is `Hard`, `Good` or `Easy` by the mix's roll.
fn rating(recalled: bool, mix: &RatingMix, roll: f32) -> Rating {
    match (recalled, roll) {
        (false, _) => Rating::Again,
        (true, r) if r < mix.hard => Rating::Hard,
        (true, r) if r < mix.hard + mix.good => Rating::Good,
        (true, _) => Rating::Easy,
    }
}

/// Rate `card` on `day` and give its next due day.
fn rate(card: &mut SimCard, day: i64, r: Rating, p: &Params) -> i64 {
    let elapsed = (day - card.last_day) as f32;
    let (memory, interval) = match card.memory {
        Some(SimMemory::Fsrs(s)) => {
            let n = next_state(&s, r, elapsed, p);
            (SimMemory::Fsrs(n), interval_days(&n, p))
        }
        Some(SimMemory::Sm2(s)) => {
            let n = sm2_next(&s, r, p.maximum_interval_days);
            (SimMemory::Sm2(n), n.interval_days.max(1))
        }
        None if card.sm2 => {
            let n = sm2_next(&sm2_initial(), r, p.maximum_interval_days);
            (SimMemory::Sm2(n), n.interval_days.max(1))
        }
        None => {
            let n = initial_state(r, p);
            (SimMemory::Fsrs(n), interval_days(&n, p))
        }
    };
    (card.memory, card.last_day, card.relearning) = (Some(memory), day, r == Rating::Again);
    day + i64::from(interval)
}

/// The pace of `card`: its pace index into the setup's paces, or the default pace.
fn pace_of(s: &SimSetup, card: &SimCard) -> Pace {
    s.paces
        .get(usize::from(card.pace))
        .copied()
        .unwrap_or_else(pace_default)
}

/// Review `card` on `day`: count it, roll recall and a rating, and return its next due day.
pub(crate) fn review(
    card: &mut SimCard,
    day: i64,
    s: &SimSetup,
    p: &Params,
    rng: &mut u64,
    count: &mut DayCount,
) -> i64 {
    let pace = pace_of(s, card);
    let recall = recall_on(card, day, p).unwrap_or(1.0);
    let mature = card.memory.is_some_and(|m| stability_of(&m) >= MATURE_DAYS);
    match (card.relearning, mature) {
        (true, _) => count.learning += 1,
        (false, true) => count.mature += 1,
        (false, false) => count.young += 1,
    }
    count.seconds += if card.relearning {
        pace.learn_s
    } else {
        pace.review_s
    };
    let recalled = next_random(rng) < recall;
    rate(card, day, rating(recalled, &s.mix, next_random(rng)), p)
}

/// First learning of a new `card` on `day`: count it and return its next due day.
pub(crate) fn learn(
    card: &mut SimCard,
    day: i64,
    s: &SimSetup,
    p: &Params,
    rng: &mut u64,
    count: &mut DayCount,
) -> i64 {
    (count.new, count.seconds) = (count.new + 1, count.seconds + pace_of(s, card).new_s);
    let recalled = next_random(rng) >= s.mix.first_again;
    rate(card, day, rating(recalled, &s.mix, next_random(rng)), p)
}
