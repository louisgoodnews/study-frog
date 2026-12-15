//! Scoring predictions by log loss, and fitting the familiarity factor on the earlier part.

use super::*;

/// The familiarity factor of one review.
pub(super) fn factor(r: &Record, p: &FactorParams) -> f32 {
    familiarity_factor(r.fam, r.state.stability, r.reviews, p)
}

/// Plain FSRS recall with the familiarity factor applied to stability.
pub(super) fn adjusted(r: &Record, p: &FactorParams, params: &Params) -> f32 {
    let state = MemState {
        stability: r.state.stability * factor(r, p),
        ..r.state
    };
    retrievability(&state, r.elapsed, params)
}

/// Mean log loss of a prediction over the records.
pub(super) fn loss(list: &[Record], predict: impl Fn(&Record) -> f32) -> f64 {
    if list.is_empty() {
        return 0.0;
    }
    let sum: f64 = list
        .iter()
        .map(|r| {
            let p = f64::from(predict(r)).clamp(1e-4, 1.0 - 1e-4);
            if r.recalled { -p.ln() } else { -(1.0 - p).ln() }
        })
        .sum();
    sum / list.len() as f64
}

/// The factor parameters with the lowest log loss on the training records.
pub(super) fn fit(train: &[Record], params: &Params) -> FactorParams {
    let base = factor_params_default();
    let mut best = (f64::MAX, base);
    for strength in STRENGTHS {
        for s_half in HALVES {
            let p = FactorParams {
                strength,
                s_half,
                ..base
            };
            let l = loss(train, |r| adjusted(r, &p, params));
            if l < best.0 {
                best = (l, p);
            }
        }
    }
    best.1
}
