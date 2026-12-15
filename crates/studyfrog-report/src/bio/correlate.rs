//! Recall accuracy split by whether a drink or a meal came just before each review.

use super::*;

/// Correlate review accuracy against preceding `Drink` (3h) and `Eat` (5h) windows.
pub fn correlate_bio_with_reviews(
    events: &[BioEvent],
    reviews: &[BioReviewPoint],
) -> BioCorrelation {
    let (mut h_ok, mut h_n) = (0usize, 0usize);
    let (mut d_ok, mut d_n) = (0usize, 0usize);
    let (mut f_ok, mut f_n) = (0usize, 0usize);
    let (mut u_ok, mut u_n) = (0usize, 0usize);

    for rev in reviews {
        let hydrated = events.iter().any(|e| {
            e.kind == BioKind::Drink
                && e.at_ms.0 <= rev.at_ms
                && (rev.at_ms - e.at_ms.0) <= HYDRATION_WINDOW_MS
        });
        if hydrated {
            h_n += 1;
            if rev.recalled {
                h_ok += 1;
            }
        } else {
            d_n += 1;
            if rev.recalled {
                d_ok += 1;
            }
        }

        let fed = events.iter().any(|e| {
            e.kind == BioKind::Eat
                && e.at_ms.0 <= rev.at_ms
                && (rev.at_ms - e.at_ms.0) <= MEAL_WINDOW_MS
        });
        if fed {
            f_n += 1;
            if rev.recalled {
                f_ok += 1;
            }
        } else {
            u_n += 1;
            if rev.recalled {
                u_ok += 1;
            }
        }
    }

    let ratio = |ok: usize, n: usize| -> Option<f64> {
        if n == 0 {
            None
        } else {
            Some(ok as f64 / n as f64)
        }
    };
    BioCorrelation {
        hydrated_accuracy: ratio(h_ok, h_n),
        dehydrated_accuracy: ratio(d_ok, d_n),
        fed_accuracy: ratio(f_ok, f_n),
        unfed_accuracy: ratio(u_ok, u_n),
        hydrated_count: h_n,
        dehydrated_count: d_n,
        fed_count: f_n,
        unfed_count: u_n,
    }
}
