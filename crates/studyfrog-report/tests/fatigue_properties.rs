#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Property tests: every fatigue sample lands in one time and one position bucket (STORY-0103).

use proptest::prelude::*;
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_report::fatigue::fatigue_report;
use studyfrog_report::session_log::SessionSample;

fn sample(run: u128, position: u32, minute: u32, latency: u32, rating: Rating) -> SessionSample {
    SessionSample {
        run: Uid(run),
        item: Uid(u128::from(position)),
        position,
        shown_t_ms: minute * 60_000,
        active_ms: minute * 60_000,
        latency_ms: Some(latency),
        item_ms: latency + 1_000,
        rating,
    }
}

proptest! {
    #[test]
    fn every_sample_is_in_one_time_bucket_and_one_position_bucket(
        minutes in proptest::collection::vec((0_u32..90, 1_u32..80, any::<bool>()), 0..60)
    ) {
        let samples: Vec<SessionSample> = minutes.iter().map(|(m, p, ok)| {
            sample(1, *p, *m, 2_000, if *ok { Rating::Good } else { Rating::Again })
        }).collect();
        let r = fatigue_report(&samples);
        prop_assert_eq!(r.by_time.iter().map(|b| b.reviews).sum::<u32>() as usize, samples.len());
        prop_assert_eq!(r.by_position.iter().map(|b| b.reviews).sum::<u32>() as usize, samples.len());
    }
}
