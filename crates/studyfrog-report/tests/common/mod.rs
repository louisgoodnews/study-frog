#![allow(dead_code)] // each test binary uses a different subset of these fixtures
//! Shared deck and setup fixtures for the CMRR integration tests.

pub mod forecast;

use studyfrog_core::memory::MemState;
use studyfrog_report::sim_engine::{Pace, RatingMix, SimCard, SimMemory, SimSetup};

/// A card with the given stability, last reviewed `ago` days before today.
pub fn card(stability: f32, ago: i64) -> SimCard {
    SimCard {
        memory: Some(SimMemory::Fsrs(MemState {
            stability,
            difficulty: 5.0,
        })),
        last_day: -ago,
        due_day: 0,
        relearning: false,
        sm2: false,
        pace: 0,
    }
}

/// A 180-day simulation setup whose learning step takes `learn_s` seconds.
pub fn setup(learn_s: f32) -> SimSetup {
    SimSetup {
        today: 0,
        days: 180,
        trajectories: 1,
        seed: 3,
        miss_probability: 0.0,
        new_per_day: 5.0,
        new_days: 180,
        mix: RatingMix {
            first_again: 0.2,
            hard: 0.1,
            good: 0.8,
        },
        paces: vec![Pace {
            new_s: 20.0,
            learn_s,
            review_s: 10.0,
        }],
    }
}

/// A deck of 600 reviewed cards and 600 new cards.
pub fn deck() -> Vec<SimCard> {
    let mut d: Vec<SimCard> = (0..600)
        .map(|i| card(1.0 + (i % 60) as f32, (i % 20) as i64))
        .collect();
    d.extend((0..600).map(|_| SimCard {
        memory: None,
        ..card(1.0, 0)
    }));
    d
}
