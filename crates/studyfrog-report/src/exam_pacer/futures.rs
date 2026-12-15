//! Simulating the futures of a stack's cards, and the recall of each card on the exam day.

use super::*;

/// Recall on the exam day of a card reviewed (and recalled, rated Good) the day before.
fn consolidated(card: &SimCard, exam_day: i64, p: &Params) -> f32 {
    let Some(m) = card.memory else { return 0.0 };
    let s = MemState {
        stability: stability_of(&m).max(0.01),
        difficulty: 5.0,
    };
    let elapsed = (exam_day - 1 - card.last_day).max(0) as f32;
    retrievability(&next_state(&s, Rating::Good, elapsed, p), 1.0, p)
}

/// Totals of one simulated future: reviews, seconds, consolidation reviews, ready cards.
pub(super) fn one_future(
    cards: &[SimCard],
    s: &SimSetup,
    i: &PacerInput,
    p: &Params,
    t: u32,
) -> (f32, f32, f32, f32) {
    let mut deck = cards.to_vec();
    let mut rng = trajectory_seed(s.seed, t);
    let days = rollout(&mut deck, s, p, &mut rng);
    let reviews: u32 = days.iter().map(day_total).sum();
    let seconds: f32 = days.iter().map(|d| d.seconds).sum();
    let (mut extra, mut ready) = (0.0_f32, 0.0_f32);
    for c in &deck {
        let r = recall_on(c, i.exam_day, p).unwrap_or(0.0);
        let lifted = r < i.target && c.memory.is_some();
        extra += f32::from(u8::from(lifted));
        let at_exam = if lifted {
            consolidated(c, i.exam_day, p)
        } else {
            r
        };
        ready += f32::from(u8::from(at_exam >= i.target));
    }
    (
        reviews as f32,
        seconds + extra * i.pace.review_s,
        extra,
        ready,
    )
}
