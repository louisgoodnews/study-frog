use super::*;

/// Easy ratings against in-time answers, over the timed answers.
pub(super) fn calibration(timed: &[(&HistoryRow, u32, u32)]) -> Option<Calibration> {
    if timed.is_empty() {
        return None;
    }
    let n = timed.len() as f32;
    let easy = timed
        .iter()
        .filter(|(r, _, _)| r.rating == Rating::Easy)
        .count() as f32;
    let in_time = timed.iter().filter(|(_, a, e)| a <= e).count() as f32;
    Some(Calibration {
        easy_share: easy / n,
        in_time_share: in_time / n,
    })
}

/// The mean gap in days between passing reviews, per week since the first review. The first review
/// of an item has no gap and is left out.
pub(super) fn consolidation(rows: &[HistoryRow]) -> Vec<(f32, f32)> {
    let Some(first) = rows.first() else {
        return Vec::new();
    };
    let mut weeks: Vec<(i64, f32, usize)> = Vec::new();
    for r in rows
        .iter()
        .filter(|r| passed(r.rating) && r.elapsed_days > 0.0)
    {
        let week = (r.at_ms - first.at_ms).max(0) / WEEK_MS;
        match weeks.last_mut() {
            Some(last) if last.0 == week => {
                last.1 += r.elapsed_days;
                last.2 += 1;
            }
            _ => weeks.push((week, r.elapsed_days, 1)),
        }
    }
    weeks
        .into_iter()
        .map(|(week, sum, n)| (week as f32, sum / n as f32))
        .collect()
}
