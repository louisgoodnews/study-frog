//! Deterministic grading of selects: all-or-nothing single select, net partial credit for multiple select.

use crate::exam_answer::choice_tag;

use super::ObjectiveGrade;

/// Deterministic all-or-nothing grading for single-select questions.
pub fn grade_single_select(
    selected: Option<usize>,
    correct_indices: &[usize],
    options: &[String],
    possible: u32,
) -> ObjectiveGrade {
    let expected = correct_indices.first().copied();
    let expected_label = expected
        .and_then(|i| options.get(i).map(|o| format!("{}. {o}", choice_tag(i))))
        .unwrap_or_else(|| "Valid option".to_owned());
    let ok = selected.is_some() && selected == expected;
    let earned = if ok { possible } else { 0 };
    ObjectiveGrade {
        earned,
        possible,
        checks: vec![(format!("Expected {expected_label}"), ok)],
    }
}

/// Deterministic net partial-credit grading for multiple-select questions:
/// `max(0, hits - wrong) / correct_count`, rounded to nearest point.
pub fn grade_multiple_select(
    selected: &[bool],
    correct_indices: &[usize],
    options: &[String],
    possible: u32,
) -> ObjectiveGrade {
    if correct_indices.is_empty() {
        return ObjectiveGrade {
            earned: 0,
            possible,
            checks: Vec::new(),
        };
    }
    let mut hits: i32 = 0;
    let mut wrong: i32 = 0;
    let mut checks = Vec::new();
    for (idx, opt) in options.iter().enumerate() {
        let picked = selected.get(idx).copied().unwrap_or(false);
        let is_correct = correct_indices.contains(&idx);
        let tag = choice_tag(idx);
        if is_correct && picked {
            hits += 1;
            checks.push((format!("Selected {tag}. {opt}"), true));
        } else if is_correct && !picked {
            checks.push((format!("Missed {tag}. {opt}"), false));
        } else if !is_correct && picked {
            wrong += 1;
            checks.push((format!("Wrongly selected {tag}. {opt}"), false));
        }
    }
    let net = (hits - wrong).max(0) as f32;
    let share = (net / correct_indices.len() as f32).clamp(0.0, 1.0);
    let earned = (possible as f32 * share).round() as u32;
    ObjectiveGrade {
        earned: earned.min(possible),
        possible,
        checks,
    }
}
