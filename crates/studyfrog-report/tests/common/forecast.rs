#![allow(dead_code)] // each test binary uses a different subset of these fixtures
//! Shared deck, rating mix and setup fixtures for the forecast and exam pacer tests.

use studyfrog_core::memory::MemState;
use studyfrog_report::sim_engine::{Pace, RatingMix, SimCard, SimMemory, SimSetup};

pub const MIX: RatingMix = RatingMix {
    first_again: 0.0,
    hard: 0.0,
    good: 1.0,
};

pub fn fsrs(stability: f32, last_day: i64, due_day: i64) -> SimCard {
    SimCard {
        memory: Some(SimMemory::Fsrs(MemState {
            stability,
            difficulty: 5.0,
        })),
        last_day,
        due_day,
        relearning: false,
        sm2: false,
        pace: 0,
    }
}

pub fn new_card() -> SimCard {
    SimCard {
        memory: None,
        ..fsrs(1.0, 0, 0)
    }
}

pub fn setup(days: usize, trajectories: u32) -> SimSetup {
    SimSetup {
        today: 100,
        days,
        trajectories,
        seed: 7,
        miss_probability: 0.0,
        new_per_day: 0.0,
        new_days: days,
        mix: MIX,
        paces: vec![Pace {
            new_s: 60.0,
            learn_s: 45.0,
            review_s: 30.0,
        }],
    }
}
