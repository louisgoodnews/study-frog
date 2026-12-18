//! One simulated future of a deck: every card's FSRS or SM-2 state is carried forward day by day, each review
//! recalled with the probability the model gives, rated like the learner rates, with days missed now and then and
//! new cards started at a steady pace (STORY-0105). Pure and seeded.

use studyfrog_core::memory::MemState;
use studyfrog_srs::fsrs::retrievability;
use studyfrog_srs::params::Params;

use crate::sim_review::{learn, review};
pub use crate::sim_types::*;
use crate::simulate::next_random;

/// Stability (days) from which a card counts as mature.
pub const MATURE_DAYS: f32 = 21.0;

/// The stability a card's memory stands for: FSRS stability, or the SM-2 interval (both are "days until recall
/// falls to 90 %").
pub fn stability_of(m: &SimMemory) -> f32 {
    match m {
        SimMemory::Fsrs(s) => s.stability,
        SimMemory::Sm2(s) => (s.interval_days as f32).max(1.0),
    }
}

/// Probability of recall on `day`, `None` for a new card.
pub fn recall_on(card: &SimCard, day: i64, p: &Params) -> Option<f32> {
    let m = card.memory?;
    let s = MemState {
        stability: stability_of(&m).max(0.01),
        difficulty: 5.0,
    };
    Some(retrievability(&s, (day - card.last_day) as f32, p))
}

/// Places an item in the simulation's bucket for its due day, relative to today.
fn schedule(buckets: &mut [Vec<u32>], today: i64, due: i64, idx: u32) {
    let at = usize::try_from(due - today).unwrap_or(0);
    if let Some(b) = buckets.get_mut(at) {
        b.push(idx);
    }
}

/// A missed day: its reviews move to the next day (or out of the horizon).
fn postpone(buckets: &mut [Vec<u32>], to: usize, due: Vec<u32>) {
    if let Some(next) = buckets.get_mut(to) {
        next.extend(due);
    }
}

/// Simulate `cards` (changed in place to their state at the end) for `s.days` days; the reviews of each day.
pub fn rollout(cards: &mut [SimCard], s: &SimSetup, p: &Params, rng: &mut u64) -> Vec<DayCount> {
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); s.days];
    let mut unseen: Vec<u32> = Vec::new();
    for (i, c) in cards.iter().enumerate() {
        match c.memory {
            Some(_) => schedule(&mut buckets, s.today, c.due_day.max(s.today), i as u32),
            None => unseen.push(i as u32),
        }
    }
    unseen.reverse();
    let (mut out, mut credit) = (vec![DayCount::default(); s.days], 0.0_f32);
    for d in 0..s.days {
        let day = s.today + d as i64;
        let due = std::mem::take(&mut buckets[d]);
        if next_random(rng) < s.miss_probability {
            postpone(&mut buckets, d + 1, due);
            continue;
        }
        for idx in due {
            let next = review(&mut cards[idx as usize], day, s, p, rng, &mut out[d]);
            schedule(&mut buckets, s.today, next, idx);
        }
        credit += if d < s.new_days { s.new_per_day } else { 0.0 };
        while credit >= 1.0 {
            let Some(idx) = unseen.pop() else { break };
            credit -= 1.0;
            let next = learn(&mut cards[idx as usize], day, s, p, rng, &mut out[d]);
            schedule(&mut buckets, s.today, next, idx);
        }
    }
    out
}

/// The seed of trajectory `t`.
pub fn trajectory_seed(seed: u64, t: u32) -> u64 {
    seed ^ u64::from(t).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}
