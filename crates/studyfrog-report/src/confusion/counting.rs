//! Comparing sorted sets, and counting the lapses that happened close together.

/// Size of the intersection of two sorted sets.
pub(super) fn common<T: Ord>(a: &[T], b: &[T]) -> usize {
    let (mut i, mut j, mut n) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => (i, j, n) = (i + 1, j + 1, n + 1),
        }
    }
    n
}

/// Jaccard similarity of two sorted sets (0 when both are empty).
pub fn jaccard(a: &[u32], b: &[u32]) -> f32 {
    let both = common(a, b);
    let union = a.len() + b.len() - both;
    if union == 0 {
        0.0
    } else {
        both as f32 / union as f32
    }
}

/// Whether some day in `days` lies within `window` days of `d`.
fn near(days: &[i64], d: i64, window: i64) -> bool {
    let i = days.partition_point(|x| *x < d - window);
    days.get(i).is_some_and(|x| *x <= d + window)
}

/// Lapses that happened close together: the smaller of "days of `a` with a lapse of `b` near" and the reverse.
pub fn co_lapses(a: &[i64], b: &[i64], window: i64) -> u32 {
    let one = a.iter().filter(|d| near(b, **d, window)).count();
    let two = b.iter().filter(|d| near(a, **d, window)).count();
    one.min(two) as u32
}
