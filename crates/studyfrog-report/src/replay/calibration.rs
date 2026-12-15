//! The calibration table: predicted against recalled, per bin.

use super::*;

/// Calibration bins of the tested records.
pub(super) fn calibration(list: &[Record], p: &FactorParams, params: &Params) -> Vec<Bin> {
    let mut sums = [(0_u32, 0.0_f64, 0.0_f64, 0.0_f64); BINS];
    for r in list {
        let i = ((r.plain * BINS as f32) as usize).min(BINS - 1);
        let s = &mut sums[i];
        s.0 += 1;
        s.1 += f64::from(r.plain);
        s.2 += f64::from(adjusted(r, p, params));
        s.3 += f64::from(u8::from(r.recalled));
    }
    sums.iter()
        .filter(|s| s.0 > 0)
        .map(|s| {
            let n = f64::from(s.0);
            Bin {
                reviews: s.0,
                plain: (s.1 / n) as f32,
                adjusted: (s.2 / n) as f32,
                recalled: (s.3 / n) as f32,
            }
        })
        .collect()
}
