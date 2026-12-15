//! The pace of a stack: the plan that keeps its cards remembered on the exam day.

use super::*;

/// The pace for `cards` (one stack's), `None` when the exam is not ahead.
pub fn exam_pace(cards: &[SimCard], i: &PacerInput, p: &Params) -> Option<ExamPace> {
    let days_left = i.exam_day - i.today;
    if days_left <= 0 {
        return None;
    }
    let buffer = i64::from(i.buffer_days).min(days_left - 1);
    let study_days = (days_left - buffer).max(1);
    let unseen = cards.iter().filter(|c| c.memory.is_none()).count();
    let volatile = cards
        .iter()
        .filter(|c| recall_on(c, i.exam_day, p).is_some_and(|r| r < i.target))
        .count();
    let required = (unseen as i64 + study_days - 1) / study_days;
    let setup = SimSetup {
        today: i.today,
        days: days_left as usize,
        trajectories: PACER_TRAJECTORIES,
        seed: i.seed,
        miss_probability: 0.0,
        new_per_day: required as f32,
        new_days: study_days as usize,
        mix: i.mix,
        paces: vec![i.pace],
    };
    let deck: Vec<SimCard> = cards.iter().map(|c| SimCard { pace: 0, ..*c }).collect();
    let n = PACER_TRAJECTORIES as f32;
    let (reviews, seconds, extra, ready) = (0..PACER_TRAJECTORIES)
        .map(|t| one_future(&deck, &setup, i, p, t))
        .fold((0.0, 0.0, 0.0, 0.0), |a, b| {
            (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3)
        });
    let ready_share = if cards.is_empty() {
        1.0
    } else {
        ready / n / cards.len() as f32
    };
    Some(ExamPace {
        days_left,
        study_days,
        unseen_items: unseen,
        volatile_items: volatile,
        required_new_per_day: required as u32,
        reviews_per_day: (reviews + extra) / n / days_left as f32,
        minutes_per_day: seconds / n / 60.0 / days_left as f32,
        consolidation_reviews: extra / n,
        ready_share,
        on_track: ready_share >= READY_SHARE,
    })
}
