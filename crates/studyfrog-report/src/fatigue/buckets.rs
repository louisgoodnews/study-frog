//! Grouping samples into buckets by minutes or by position, and reading a bucket's recall.

use super::*;

/// Recall share of a bucket.
pub fn pace_rate(b: &PaceBucket) -> Option<f32> {
    (b.reviews > 0).then(|| b.recalled as f32 / b.reviews as f32)
}

/// The index of the bucket of `x`: the last edge at or below it.
fn bucket_of(edges: &[u32], x: u32) -> usize {
    edges.iter().rposition(|e| x >= *e).unwrap_or(0)
}

/// Buckets the samples by `key`, and fills each bucket's counts and percentiles.
pub(super) fn fill(
    edges: &[u32],
    samples: &[&SessionSample],
    key: impl Fn(&SessionSample) -> u32,
) -> Vec<PaceBucket> {
    let mut ms: Vec<Vec<u32>> = vec![Vec::new(); edges.len()];
    let mut out: Vec<PaceBucket> = (0..edges.len())
        .map(|i| PaceBucket {
            from: edges[i],
            to: edges.get(i + 1).copied().unwrap_or(u32::MAX),
            ..PaceBucket::default()
        })
        .collect();
    for s in samples {
        let i = bucket_of(edges, key(s));
        add(&mut out[i], s);
        ms[i].extend(s.latency_ms);
    }
    out.iter_mut()
        .zip(ms.iter_mut())
        .for_each(|(b, m)| percentiles(b, m));
    out
}
