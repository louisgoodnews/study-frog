//! Deterministic grading of fill-in-the-gaps answers, with the gap normalization they compare.

use super::ObjectiveGrade;

/// Normalize a gap fill for comparison: trim, collapse whitespace, lowercase, strip trailing punctuation.
pub fn normalize_gap(raw: &str) -> String {
    let collapsed = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    collapsed
        .trim_end_matches(['.', ',', ';', ':', '!', '?'])
        .trim()
        .to_owned()
}

/// Deterministic per-gap grading using [`normalize_gap`].
pub fn grade_fill_in_gaps(
    given: &[String],
    expected_gaps: &[String],
    possible: u32,
) -> ObjectiveGrade {
    if expected_gaps.is_empty() {
        return ObjectiveGrade {
            earned: 0,
            possible,
            checks: Vec::new(),
        };
    }
    let mut matched = 0usize;
    let mut checks = Vec::with_capacity(expected_gaps.len());
    for (i, exp) in expected_gaps.iter().enumerate() {
        let user_text = given.get(i).map(String::as_str).unwrap_or("");
        let ok = !exp.trim().is_empty() && normalize_gap(user_text) == normalize_gap(exp);
        if ok {
            matched += 1;
        }
        checks.push((format!("Gap [{}]: {}", i + 1, exp.trim()), ok));
    }
    let share = matched as f32 / expected_gaps.len() as f32;
    let earned = (possible as f32 * share).round() as u32;
    ObjectiveGrade {
        earned: earned.min(possible),
        possible,
        checks,
    }
}
