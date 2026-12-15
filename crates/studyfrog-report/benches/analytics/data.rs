//! Simulated inputs for the benchmarks: the review history, the card deck and the simulation setup.

use super::*;

pub(super) fn history() -> Vec<DatedReview> {
    simulate_history(
        &SimConfig {
            seed: 1,
            days: 400,
            new_per_day: 40,
            miss_percent: 10,
        },
        &params_default(),
    )
}

pub(super) fn deck(n: i64) -> Vec<studyfrog_report::sim_engine::SimCard> {
    use studyfrog_core::memory::MemState;
    use studyfrog_report::sim_engine::{SimCard, SimMemory};
    (0..n)
        .map(|i| SimCard {
            memory: (i % 5 != 0).then_some(SimMemory::Fsrs(MemState {
                stability: 1.0 + (i % 120) as f32,
                difficulty: 5.0,
            })),
            last_day: -(i % 30),
            due_day: i % 40,
            relearning: false,
            sm2: false,
            pace: 0,
        })
        .collect()
}

pub(super) fn sim_setup(days: usize, trajectories: u32) -> studyfrog_report::sim_engine::SimSetup {
    use studyfrog_report::sim_engine::{RatingMix, SimSetup, pace_default};
    SimSetup {
        today: 0,
        days,
        trajectories,
        seed: 1,
        miss_probability: 0.1,
        new_per_day: 10.0,
        new_days: days,
        mix: RatingMix {
            first_again: 0.2,
            hard: 0.1,
            good: 0.8,
        },
        paces: vec![pace_default()],
    }
}
