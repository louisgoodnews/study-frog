//! Rank statistics: the area under the ROC curve, and the Spearman correlation.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

/// Area under the ROC curve: the chance that a recalled review had a higher value than a forgotten one.
pub(super) fn auc(points: &[(f32, bool)]) -> f64 {
    let (mut wins, mut pairs) = (0.0_f64, 0.0_f64);
    let lost: Vec<f32> = points.iter().filter(|p| !p.1).map(|p| p.0).collect();
    for (v, _) in points.iter().filter(|p| p.1) {
        for l in &lost {
            pairs += 1.0;
            wins += if v > l {
                1.0
            } else if v == l {
                0.5
            } else {
                0.0
            };
        }
    }
    wins / pairs
}

/// Spearman rank correlation.
pub(super) fn spearman(pairs: &[(f32, f32)]) -> f64 {
    fn ranks(v: &[f32]) -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|a, b| v[*a].total_cmp(&v[*b]));
        let mut r = vec![0.0; v.len()];
        let mut i = 0;
        while i < idx.len() {
            let mut j = i;
            while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[i]] {
                j += 1;
            }
            for k in i..=j {
                r[idx[k]] = (i + j) as f64 / 2.0;
            }
            i = j + 1;
        }
        r
    }
    let (a, b): (Vec<f32>, Vec<f32>) = pairs.iter().copied().unzip();
    let (ra, rb) = (ranks(&a), ranks(&b));
    let n = ra.len() as f64;
    let (ma, mb) = (ra.iter().sum::<f64>() / n, rb.iter().sum::<f64>() / n);
    let cov: f64 = ra.iter().zip(&rb).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let (va, vb): (f64, f64) = (
        ra.iter().map(|x| (x - ma).powi(2)).sum(),
        rb.iter().map(|y| (y - mb).powi(2)).sum(),
    );
    cov / (va * vb).sqrt()
}
