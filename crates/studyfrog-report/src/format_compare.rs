//! The opt-in format comparison, reported (STORY-0260). First-try accuracy per format, and the difference between
//! two formats with a 95% interval (Newcombe's method on Wilson intervals). No figure is produced until each format
//! has `MIN_ARM_SAMPLE` items; every figure says "for your items, so far". Pure.

use studyfrog_core::format_compare::{
    COMPARED_FORMATS, ComparedFormat, MIN_ARM_SAMPLE, compared_format_name,
};

/// z for a 95% interval.
const Z95: f64 = 1.96;

/// One format's first-try record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arm {
    /// The format.
    pub format: ComparedFormat,
    /// Scored items in this format.
    pub n: usize,
    /// Of those, right on the first try.
    pub correct: usize,
}

/// Tally first-try outcomes per format, in the fixed format order.
pub fn arms(outcomes: &[(ComparedFormat, bool)]) -> Vec<Arm> {
    COMPARED_FORMATS
        .into_iter()
        .map(|format| {
            let mine = outcomes.iter().filter(|(f, _)| *f == format);
            let (n, correct) = mine.fold((0, 0), |(n, c), (_, ok)| (n + 1, c + usize::from(*ok)));
            Arm { format, n, correct }
        })
        .collect()
}

/// Wilson score interval for `correct` of `n`, as proportions. `n` must be positive.
fn wilson(correct: usize, n: usize) -> (f64, f64, f64) {
    let n_f = n as f64;
    let p = correct as f64 / n_f;
    let z2 = Z95 * Z95;
    let denom = 1.0 + z2 / n_f;
    let centre = (p + z2 / (2.0 * n_f)) / denom;
    let half = Z95 * (p * (1.0 - p) / n_f + z2 / (4.0 * n_f * n_f)).sqrt() / denom;
    (p, (centre - half).max(0.0), (centre + half).min(1.0))
}

/// Human name of a format in the copy.
fn label(f: ComparedFormat) -> &'static str {
    match f {
        ComparedFormat::Flip => "Flip",
        ComparedFormat::Type => "Type",
        ComparedFormat::Cloze => "Cloze",
        ComparedFormat::Match => "Match",
    }
}

/// The comparison of `a` against `b` as one line of copy. Below the sample minimum in either arm it states that
/// no benefit is shown and gives no figure. Otherwise it gives the difference in percentage points, its 95%
/// interval, and the words "for your items, so far".
pub fn benefit_line(a: &Arm, b: &Arm) -> String {
    benefit_line_for("first-try accuracy", a, b)
}

/// `benefit_line` for a named measure, such as "first-try accuracy" or "delayed recall accuracy".
pub fn benefit_line_for(measure: &str, a: &Arm, b: &Arm) -> String {
    let pair = format!("{} against {}", label(a.format), label(b.format));
    if a.n < MIN_ARM_SAMPLE || b.n < MIN_ARM_SAMPLE {
        return format!(
            "{pair}: not enough yet. Each format needs {MIN_ARM_SAMPLE} scored items; you have {} and {}. No benefit is shown.",
            a.n, b.n
        );
    }
    let (pa, la, ua) = wilson(a.correct, a.n);
    let (pb, lb, ub) = wilson(b.correct, b.n);
    let diff = pa - pb;
    let low = diff - ((pa - la).powi(2) + (ub - pb).powi(2)).sqrt();
    let high = diff + ((ua - pa).powi(2) + (pb - lb).powi(2)).sqrt();
    format!(
        "{pair}: {measure} {:+.1} points (95% interval {:+.1} to {:+.1}), for your items, so far. \
         Preference is not evidence of benefit.",
        diff * 100.0,
        low * 100.0,
        high * 100.0
    )
}

/// Every pair of formats as copy, in the fixed order. `name` keys are the persisted words (for logs and tests).
pub fn comparison_lines(outcomes: &[(ComparedFormat, bool)]) -> Vec<(String, String)> {
    comparison_lines_for(outcomes, "first-try accuracy")
}

/// `comparison_lines` for a named measure.
pub fn comparison_lines_for(
    outcomes: &[(ComparedFormat, bool)],
    measure: &str,
) -> Vec<(String, String)> {
    let tallies = arms(outcomes);
    let mut out = Vec::new();
    for (i, a) in tallies.iter().enumerate() {
        for b in tallies.iter().skip(i + 1) {
            let key = format!(
                "{}-{}",
                compared_format_name(a.format),
                compared_format_name(b.format)
            );
            out.push((key, benefit_line_for(measure, a, b)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm(format: ComparedFormat, n: usize, correct: usize) -> Arm {
        Arm { format, n, correct }
    }

    #[test]
    fn tallies_count_each_format() {
        let outcomes = [
            (ComparedFormat::Flip, true),
            (ComparedFormat::Flip, false),
            (ComparedFormat::Type, true),
        ];
        let tallies = arms(&outcomes);
        assert_eq!(tallies[0], arm(ComparedFormat::Flip, 2, 1));
        assert_eq!(tallies[1], arm(ComparedFormat::Type, 1, 1));
        assert_eq!(tallies[3], arm(ComparedFormat::Match, 0, 0));
    }

    #[test]
    fn below_the_minimum_no_figure_is_shown() {
        let line = benefit_line(
            &arm(ComparedFormat::Flip, MIN_ARM_SAMPLE - 1, MIN_ARM_SAMPLE - 1),
            &arm(ComparedFormat::Type, 100, 10),
        );
        assert!(line.contains("not enough yet"), "{line}");
        assert!(line.contains("No benefit is shown"), "{line}");
        assert!(!line.contains('%') && !line.contains("points"), "{line}");
        assert!(!line.contains("so far"), "{line}");
    }

    #[test]
    fn at_the_minimum_the_figure_has_an_interval_and_the_so_far_words() {
        let line = benefit_line(
            &arm(ComparedFormat::Flip, MIN_ARM_SAMPLE, MIN_ARM_SAMPLE),
            &arm(ComparedFormat::Type, MIN_ARM_SAMPLE, 0),
        );
        assert!(line.contains("95% interval"), "{line}");
        assert!(line.contains("for your items, so far"), "{line}");
        assert!(line.contains("+100.0 points"), "{line}");
    }

    #[test]
    fn an_even_split_gives_zero_difference_with_an_interval_around_it() {
        let line = benefit_line(
            &arm(ComparedFormat::Flip, 40, 20),
            &arm(ComparedFormat::Type, 40, 20),
        );
        assert!(line.contains("+0.0 points"), "{line}");
        let (lo, hi) = (
            line.split("interval ").nth(1).unwrap_or_default(),
            line.split(" to ").nth(1).unwrap_or_default(),
        );
        assert!(lo.starts_with("-") && hi.starts_with("+"), "{line}");
    }

    #[test]
    fn wilson_stays_in_bounds_at_the_extremes() {
        let (p, lo, hi) = wilson(0, 20);
        assert!(p == 0.0 && lo == 0.0 && hi > 0.0 && hi < 1.0);
        let (p, lo, hi) = wilson(20, 20);
        assert!(p == 1.0 && lo > 0.0 && hi == 1.0);
    }

    #[test]
    fn comparison_lines_cover_each_pair_once() {
        assert_eq!(comparison_lines(&[]).len(), 6);
    }
}
