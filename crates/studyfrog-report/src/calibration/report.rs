//! The calibration report: per-day buckets, and the overall figures built from them.

use super::*;

/// Pure calculation of self-assessment calibration against measured review performance.
pub fn calibration_report(
    entries: &[DiaryRatingPoint],
    reviews: &[CalibrationReview],
) -> CalibrationReport {
    let mut dates = BTreeSet::new();
    for e in entries {
        dates.insert(e.date);
    }
    for r in reviews {
        dates.insert(r.date);
    }

    let mut buckets = Vec::with_capacity(dates.len());
    let mut entries_used = 0_usize;
    let mut all_self_scores = Vec::new();
    let mut all_fams = Vec::new();
    let mut daily_gaps = Vec::new();

    for date in dates {
        let day_entries: Vec<&DiaryRatingPoint> =
            entries.iter().filter(|e| e.date == date).collect();
        let (self_score, scores) = day_self_score(&day_entries);
        entries_used += scores.len();
        all_self_scores.extend(scores);

        let day_reviews: Vec<&CalibrationReview> =
            reviews.iter().filter(|r| r.date == date).collect();
        let (accuracy, familiarity, _recalled) = day_review_metrics(&day_reviews);
        all_fams.extend(day_reviews.iter().filter_map(|r| r.familiarity));

        let gap = match (self_score, accuracy) {
            (Some(s), Some(a)) => {
                let g = s - a;
                daily_gaps.push(g);
                Some(g)
            }
            _ => None,
        };

        buckets.push(CalibrationBucket {
            date,
            entries: day_entries.len(),
            reviews: day_reviews.len(),
            self_score,
            accuracy,
            familiarity,
            gap,
        });
    }

    let mean_self_score = (!all_self_scores.is_empty())
        .then(|| all_self_scores.iter().sum::<f32>() / all_self_scores.len() as f32);

    let total_accuracy: f32 = reviews.iter().map(review_accuracy).sum();
    let mean_accuracy = (!reviews.is_empty()).then(|| total_accuracy / reviews.len() as f32);

    let mean_familiarity =
        (!all_fams.is_empty()).then(|| all_fams.iter().sum::<f32>() / all_fams.len() as f32);

    let (delta, score, bias) = compute_metrics(&daily_gaps, mean_self_score, mean_accuracy);

    CalibrationReport {
        entries_used,
        reviews_evaluated: reviews.len(),
        mean_self_score,
        mean_accuracy,
        mean_familiarity,
        delta,
        score,
        bias,
        buckets,
    }
}
